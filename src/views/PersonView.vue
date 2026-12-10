<script setup lang="ts">
import { computed, ref, watch, onMounted } from 'vue';
import { useAppState } from '../composables/useAppState';
import { useCopyFeedback } from '../composables/useCopyFeedback';
import { useFavoritePeople } from '../composables/useFavoritePeople';
import { visibleCredits, creditDate, creditKey, allCreditKeys } from '../personCredits';
import PosterActions from '../components/PosterActions.vue';

const {
  selectedPerson,
  personPageContainerRef,
  closePersonDetails,
  openGoogleSearch,
  openMediaDetails,
  addToWatchlist,
  watchlistMediaIds,
  TMDB_IMG,
} = useAppState();

const { copiedKey, copy } = useCopyFeedback();
const person = computed(() => selectedPerson.value);

// Add this actor to (or remove from) the Actors list
const {
  ids: favoritePeopleIds,
  byId: favoritePeopleById,
  load: loadFavoritePeople,
  toggle: toggleFavoritePerson,
  markReviewed,
  clearReview,
  setNewCount,
} = useFavoritePeople();
onMounted(loadFavoritePeople);
const isFavoritePerson = computed(() => favoritePeopleIds.value.has(person.value.id));

const bioExpanded = ref(false);
watch(() => person.value.id, () => { bioExpanded.value = false; });

// Newest first; see personCredits.ts
const visible = computed(() => visibleCredits(person.value));
const movies = computed(() => visible.value.movies);
const shows = computed(() => visible.value.shows);

// "Reviewed up to here": titles that appeared after the review go above a divider
const review = computed(() => {
  const fav = favoritePeopleById.value.get(person.value.id);
  return fav?.reviewed_at ? { at: fav.reviewed_at, keys: new Set(fav.reviewed_keys) } : null;
});
const reviewedLabel = computed(() =>
  review.value
    ? new Date(review.value.at).toLocaleDateString('en-GB', { day: 'numeric', month: 'short', year: 'numeric' })
    : ''
);
const sections = computed(() =>
  [
    { title: 'Movies', items: movies.value },
    { title: 'TV Shows', items: shows.value },
  ].map((section) => {
    const r = review.value;
    if (!r) return { ...section, groups: [{ key: 'all', items: section.items, isNew: false }] };
    const fresh = section.items.filter((credit) => !r.keys.has(creditKey(credit)));
    const seen = section.items.filter((credit) => r.keys.has(creditKey(credit)));
    return {
      ...section,
      groups: [
        { key: 'new', items: fresh, isNew: true },
        { key: 'seen', items: seen, isNew: false },
      ].filter((group) => group.items.length > 0),
    };
  })
);
const newCount = computed(() =>
  sections.value.reduce((n, s) => n + s.groups.filter((g) => g.isNew).reduce((m, g) => m + g.items.length, 0), 0)
);
// Keep the badge on the Actors list in step with what this page shows
watch([newCount, review, () => person.value.loaded], () => {
  if (review.value && person.value.loaded) setNewCount(person.value.id, newCount.value);
});
const markPersonReviewed = () => markReviewed(person.value, allCreditKeys(person.value));

const creditYear = (credit: any) => creditDate(credit).slice(0, 4);

// birthday is a plain YYYY-MM-DD date, so format it in UTC to keep the same day
const birthdayLabel = computed(() =>
  person.value.birthday
    ? new Date(person.value.birthday).toLocaleDateString('en-GB', { day: 'numeric', month: 'long', year: 'numeric', timeZone: 'UTC' })
    : null
);
</script>
<template>
  <div
    ref="personPageContainerRef"
    class="-mx-6 h-screen overflow-y-auto pb-24"
  >
    <div class="px-6 pt-4 pb-4 border-b border-gray-200">
      <button @click="closePersonDetails" aria-label="Back" class="p-2 hover:bg-gray-100 rounded-full">
        <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15 19l-7-7 7-7"/>
        </svg>
      </button>
    </div>
    <div class="px-6 py-6 space-y-8">
      <div class="flex gap-6 items-start">
        <div class="relative w-32 flex-shrink-0">
          <img
            v-if="person.profile_path"
            :src="`${TMDB_IMG}w185${person.profile_path}`"
            :alt="person.name"
            class="w-full aspect-[2/3] object-cover rounded-lg bg-gray-200"
          />
          <div v-else class="w-full aspect-[2/3] rounded-lg bg-gray-200" />
          <!-- Same corner button as the movies: + adds to the Actors list, the green check removes -->
          <button
            @click="toggleFavoritePerson(person)"
            :class="[
              'absolute top-1 right-1 w-7 h-7 flex items-center justify-center rounded shadow transition-colors',
              isFavoritePerson ? 'bg-green-500 hover:bg-green-600 text-white' : 'bg-yellow-400 hover:bg-yellow-500 text-black',
            ]"
            :title="isFavoritePerson ? 'Remove from Actors' : 'Add to Actors'"
            :aria-label="isFavoritePerson ? 'Remove from Actors' : 'Add to Actors'"
          >
            <svg v-if="isFavoritePerson" class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M5 13l4 4L19 7"/>
            </svg>
            <svg v-else class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M12 4v16m8-8H4"/>
            </svg>
          </button>
        </div>
        <div class="flex-1 min-w-0 space-y-3">
          <h1
            class="text-3xl font-bold cursor-pointer"
            title="Click to copy"
            @click="copy(person.name)"
          >
            {{ person.name }}
            <span v-if="copiedKey" class="ml-2 align-middle text-sm font-semibold text-yellow-500">Copied</span>
          </h1>
          <p v-if="birthdayLabel || person.place_of_birth" class="text-gray-500">
            {{ [birthdayLabel, person.place_of_birth].filter(Boolean).join(' • ') }}
          </p>
          <div class="flex flex-wrap items-center gap-2">
          <button
            @click="openGoogleSearch(person.name)"
            class="inline-flex items-center gap-2 px-4 py-1.5 rounded-full text-sm font-semibold bg-yellow-400 hover:bg-yellow-500 text-black transition-colors"
          >
            <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <circle cx="11" cy="11" r="8" stroke-width="2"/>
              <line x1="21" y1="21" x2="16.65" y2="16.65" stroke-width="2"/>
            </svg>
            Search on Google
          </button>
          <!-- "I went through this actor's titles up to now" -->
          <template v-if="person.loaded">
            <button
              v-if="!review || newCount > 0"
              @click="markPersonReviewed"
              class="inline-flex items-center gap-2 px-4 py-1.5 rounded-full text-sm font-semibold bg-gray-900 hover:bg-black text-white transition-colors"
            >
              <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M5 13l4 4L19 7"/>
              </svg>
              {{ review ? `Mark ${newCount} new as reviewed` : 'Mark as reviewed' }}
            </button>
            <span
              v-else
              class="inline-flex items-center gap-2 px-4 py-1.5 rounded-full text-sm font-semibold bg-green-100 text-green-700"
            >
              <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M5 13l4 4L19 7"/>
              </svg>
              Reviewed · {{ reviewedLabel }}
            </span>
            <button
              v-if="review"
              @click="clearReview(person.id)"
              class="text-sm font-semibold text-gray-400 hover:text-red-600"
              title="Remove the reviewed mark"
            >
              Unmark
            </button>
          </template>
          </div>
          <div v-if="person.biography">
            <p class="text-gray-700 whitespace-pre-line" :class="{ 'line-clamp-4': !bioExpanded }">{{ person.biography }}</p>
            <button @click="bioExpanded = !bioExpanded" class="mt-1 text-sm font-semibold text-gray-500 hover:text-blue-600">
              {{ bioExpanded ? 'Less' : 'More' }}
            </button>
          </div>
        </div>
      </div>
      <p v-if="person.failed" class="text-center text-gray-400 py-10">Couldn't load this actor's titles. Check your connection.</p>
      <div v-else-if="!person.loaded" class="grid grid-cols-3 sm:grid-cols-5 md:grid-cols-7 lg:grid-cols-10 gap-3">
        <div v-for="n in 10" :key="n" class="aspect-[2/3] rounded-md bg-gray-200 animate-pulse"></div>
      </div>
      <template v-else>
        <template v-for="section in sections" :key="section.title">
          <section v-if="section.items.length > 0">
            <h2 class="text-xl font-bold mb-3">
              {{ section.title }}
              <span class="text-sm font-medium text-gray-500">{{ section.items.length }}</span>
            </h2>
            <template v-for="group in section.groups" :key="group.key">
            <p v-if="group.isNew" class="mb-2 text-sm font-bold text-yellow-600">
              New since you reviewed · {{ group.items.length }}
            </p>
            <!-- Divider: everything below was already there when the actor was reviewed -->
            <div
              v-else-if="review"
              class="flex items-center gap-3 text-xs font-semibold uppercase tracking-wide text-gray-400"
              :class="section.groups.length > 1 ? 'my-5' : 'mb-3'"
            >
              <div class="h-px flex-1 bg-gray-300"></div>
              Reviewed up to here · {{ reviewedLabel }}
              <div class="h-px flex-1 bg-gray-300"></div>
            </div>
            <div class="grid grid-cols-3 sm:grid-cols-5 md:grid-cols-7 lg:grid-cols-10 gap-3">
              <div
                v-for="credit in group.items"
                :key="credit.id"
                class="cursor-pointer group"
                @click="openMediaDetails(credit, credit.media_type)"
              >
                <div class="relative">
                  <img
                    :src="`${TMDB_IMG}w185${credit.poster_path}`"
                    :alt="credit.title || credit.name"
                    loading="lazy"
                    class="w-full aspect-[2/3] object-cover rounded-md bg-gray-200 group-hover:opacity-90 transition-opacity"
                    :class="{ 'ring-2 ring-yellow-400': group.isNew }"
                  />
                  <!-- Download moves down while the add button holds the corner -->
                  <PosterActions :media-id="credit.id" :release-date="credit.release_date" :media-type="credit.media_type" :title="credit.title || credit.name" :below="!watchlistMediaIds.has(credit.id)" />
                  <!-- Add to library; titles already added show nothing -->
                  <button
                    v-if="!watchlistMediaIds.has(credit.id)"
                    @click.stop="addToWatchlist(credit.id, credit.media_type)"
                    class="absolute top-1 right-1 w-6 h-6 flex items-center justify-center rounded bg-yellow-400 hover:bg-yellow-500 shadow transition-colors"
                    title="Add"
                    aria-label="Add"
                  >
                    <svg class="w-4 h-4 text-black" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                      <path stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M12 4v16m8-8H4" />
                    </svg>
                  </button>
                </div>
                <p class="mt-1 text-xs font-medium text-gray-800 truncate" :title="credit.title || credit.name">{{ credit.title || credit.name }}</p>
                <p class="text-xs text-gray-500 truncate" :title="credit.character">
                  {{ [creditYear(credit), credit.character].filter(Boolean).join(' • ') }}
                </p>
              </div>
            </div>
            </template>
          </section>
        </template>
      </template>
    </div>
  </div>
</template>
