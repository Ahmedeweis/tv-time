<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { useAppState } from '../composables/useAppState';
import { useCopyFeedback } from '../composables/useCopyFeedback';
import PosterActions from '../components/PosterActions.vue';

const {
  selectedPerson,
  personPageContainerRef,
  closePersonDetails,
  openGoogleSearch,
  openMediaDetails,
  TMDB_IMG,
} = useAppState();

const { copiedKey, copy } = useCopyFeedback();
const person = computed(() => selectedPerson.value);

const bioExpanded = ref(false);
watch(() => person.value.id, () => { bioExpanded.value = false; });

// TMDB genres for News, Reality and Talk: mostly the actor appearing as themselves
const HIDDEN_TV_GENRES = new Set([10763, 10764, 10767]);

const creditDate = (credit: any): string => credit.release_date || credit.first_air_date || '';

// Newest first, titles without a date last (the empty string sorts lowest).
// The same title can appear once per role, so keep only the first.
const credits = computed(() => {
  const seen = new Set<string>();
  return ((person.value.combined_credits?.cast ?? []) as any[])
    .filter((credit) => {
      const key = `${credit.media_type}-${credit.id}`;
      if (seen.has(key) || !credit.poster_path) return false;
      seen.add(key);
      return true;
    })
    .sort((a, b) => creditDate(b).localeCompare(creditDate(a)));
});
const movies = computed(() => credits.value.filter((credit) => credit.media_type === 'movie'));
const shows = computed(() =>
  credits.value.filter((credit) =>
    credit.media_type === 'tv' && !(credit.genre_ids ?? []).some((id: number) => HIDDEN_TV_GENRES.has(id))
  )
);
const sections = computed(() => [
  { title: 'Movies', items: movies.value },
  { title: 'TV Shows', items: shows.value },
]);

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
        <img
          v-if="person.profile_path"
          :src="`${TMDB_IMG}w185${person.profile_path}`"
          :alt="person.name"
          class="w-32 aspect-[2/3] object-cover rounded-lg bg-gray-200 flex-shrink-0"
        />
        <div v-else class="w-32 aspect-[2/3] rounded-lg bg-gray-200 flex-shrink-0" />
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
            <div class="grid grid-cols-3 sm:grid-cols-5 md:grid-cols-7 lg:grid-cols-10 gap-3">
              <div
                v-for="credit in section.items"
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
                  />
                  <PosterActions :media-id="credit.id" :release-date="credit.release_date" :media-type="credit.media_type" :title="credit.title || credit.name" />
                </div>
                <p class="mt-1 text-xs font-medium text-gray-800 truncate" :title="credit.title || credit.name">{{ credit.title || credit.name }}</p>
                <p class="text-xs text-gray-500 truncate" :title="credit.character">
                  {{ [creditYear(credit), credit.character].filter(Boolean).join(' • ') }}
                </p>
              </div>
            </div>
          </section>
        </template>
      </template>
    </div>
  </div>
</template>
