<script setup lang="ts">
import { ref, onMounted, onBeforeUnmount, nextTick } from 'vue';
import { useAppState } from '../composables/useAppState';
import { useFavoritePeople } from '../composables/useFavoritePeople';

// The favorite actors list: search TMDB people, add or remove actors,
// and open an actor's page (with all their movies) from their photo.
const { goBackFromFavoritePeople, openPersonDetails, TMDB_IMG } = useAppState();
const {
  people,
  loaded,
  ids,
  query,
  results,
  searching,
  searchFailed,
  load,
  newCounts,
  checkUpdates,
  markReviewedFromList,
  reviewing,
  clearReview,
  askRemove,
  toggle,
  search,
  getScroll,
  saveScroll,
} = useFavoritePeople();

const containerRef = ref<HTMLElement | null>(null);
const inputRef = ref<HTMLInputElement | null>(null);

// Search while typing, after a short pause
let timer: ReturnType<typeof setTimeout> | undefined;
const onInput = () => {
  clearTimeout(timer);
  timer = setTimeout(() => search(query.value), 400);
};
const searchNow = () => {
  clearTimeout(timer);
  search(query.value);
};
const clearSearch = () => {
  clearTimeout(timer);
  query.value = '';
  search('');
  inputRef.value?.focus();
};

const knownFor = (person: any): string =>
  ((person.known_for ?? []) as any[])
    .map((k) => k.title || k.name)
    .filter(Boolean)
    .slice(0, 2)
    .join(', ');

onMounted(async () => {
  // Coming back from an actor's page: same scroll as before
  nextTick(() => {
    if (containerRef.value) containerRef.value.scrollTop = getScroll();
  });
  await load();
  if (!people.value.length && !query.value) inputRef.value?.focus();
  checkUpdates();
});
onBeforeUnmount(() => {
  clearTimeout(timer);
  if (containerRef.value) saveScroll(containerRef.value.scrollTop);
});
</script>
<template>
  <div ref="containerRef" class="-mx-6 h-screen overflow-y-auto pb-24">
    <div class="px-3 md:px-6 pt-4 pb-4 border-b border-gray-200 space-y-3">
      <div class="flex items-center gap-2 md:gap-4">
        <button @click="goBackFromFavoritePeople" aria-label="Back" class="p-2 hover:bg-gray-100 rounded-full">
          <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15 19l-7-7 7-7"/>
          </svg>
        </button>
        <div class="flex-1 min-w-0">
          <h1 class="text-xl font-bold truncate">Actors</h1>
          <p class="text-xs text-gray-500">{{ people.length }} {{ people.length === 1 ? 'actor' : 'actors' }}</p>
        </div>
      </div>
      <form class="relative" @submit.prevent="searchNow">
        <svg class="w-4 h-4 absolute left-4 top-1/2 -translate-y-1/2 text-gray-400 pointer-events-none" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <circle cx="11" cy="11" r="8" stroke-width="2"/>
          <line x1="21" y1="21" x2="16.65" y2="16.65" stroke-width="2"/>
        </svg>
        <input
          ref="inputRef"
          v-model="query"
          @input="onInput"
          type="text"
          placeholder="Search for an actor to add"
          class="w-full pl-10 pr-10 py-2.5 rounded-full bg-gray-100 focus:bg-white border border-transparent focus:border-gray-300 outline-none text-sm"
        />
        <button
          v-if="query"
          type="button"
          @click="clearSearch"
          aria-label="Clear search"
          class="absolute right-2 top-1/2 -translate-y-1/2 p-1.5 rounded-full text-gray-400 hover:text-gray-700 hover:bg-gray-200"
        >
          <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12"/>
          </svg>
        </button>
      </form>
    </div>

    <div class="px-3 md:px-6 py-4 space-y-8">
      <!-- Search results (actors only) -->
      <section v-if="query.trim()">
        <h2 class="text-lg font-bold mb-3">Search results</h2>
        <p v-if="searchFailed" class="text-center text-gray-400 py-6">Couldn't search. Check your connection.</p>
        <p v-else-if="searching && !results.length" class="text-center text-gray-400 py-6">Searching…</p>
        <p v-else-if="!results.length" class="text-center text-gray-400 py-6">No actors found.</p>
        <div v-else class="grid grid-cols-3 sm:grid-cols-5 md:grid-cols-7 lg:grid-cols-10 gap-3">
          <div v-for="person in results" :key="person.id">
            <div class="relative">
              <button
                class="block w-full cursor-pointer hover:opacity-90 transition-opacity"
                :title="`Open ${person.name}`"
                @click="openPersonDetails(person)"
              >
                <img
                  v-if="person.profile_path"
                  :src="`${TMDB_IMG}w185${person.profile_path}`"
                  :alt="person.name"
                  loading="lazy"
                  class="w-full aspect-[2/3] object-cover rounded-md bg-gray-200"
                />
                <div v-else class="w-full aspect-[2/3] rounded-md bg-gray-200 flex items-center justify-center text-gray-400">
                  <svg class="w-10 h-10" fill="currentColor" viewBox="0 0 24 24">
                    <path d="M12 12a5 5 0 100-10 5 5 0 000 10zm0 2c-4.42 0-8 2.24-8 5v1h16v-1c0-2.76-3.58-5-8-5z"/>
                  </svg>
                </div>
              </button>
              <!-- Add to the list; a green check means already added (tap again to remove) -->
              <button
                @click="toggle(person)"
                :class="[
                  'absolute top-1 right-1 w-7 h-7 flex items-center justify-center rounded shadow transition-colors',
                  ids.has(person.id) ? 'bg-green-500 hover:bg-green-600 text-white' : 'bg-yellow-400 hover:bg-yellow-500 text-black',
                ]"
                :title="ids.has(person.id) ? 'Remove from list' : 'Add to list'"
                :aria-label="ids.has(person.id) ? 'Remove from list' : 'Add to list'"
              >
                <svg v-if="ids.has(person.id)" class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M5 13l4 4L19 7"/>
                </svg>
                <svg v-else class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M12 4v16m8-8H4"/>
                </svg>
              </button>
            </div>
            <p class="mt-1 text-xs font-semibold text-gray-800 truncate" :title="person.name">{{ person.name }}</p>
            <p class="text-xs text-gray-500 truncate" :title="knownFor(person)">{{ knownFor(person) }}</p>
          </div>
        </div>
      </section>

      <!-- The list -->
      <section>
        <h2 v-if="query.trim()" class="text-lg font-bold mb-3">Your actors</h2>
        <p v-if="loaded && !people.length" class="text-center text-gray-400 py-10">No actors yet. Search above to add one.</p>
        <div v-else class="grid grid-cols-3 sm:grid-cols-5 md:grid-cols-7 lg:grid-cols-10 gap-3">
          <div v-for="person in people" :key="person.id" class="group">
            <div class="relative">
              <button
                class="block w-full cursor-pointer hover:opacity-90 transition-opacity"
                :title="`Open ${person.name}`"
                @click="openPersonDetails(person)"
              >
                <img
                  v-if="person.profile_path"
                  :src="`${TMDB_IMG}w185${person.profile_path}`"
                  :alt="person.name"
                  loading="lazy"
                  class="w-full aspect-[2/3] object-cover rounded-md bg-gray-200"
                />
                <div v-else class="w-full aspect-[2/3] rounded-md bg-gray-200 flex items-center justify-center text-gray-400">
                  <svg class="w-10 h-10" fill="currentColor" viewBox="0 0 24 24">
                    <path d="M12 12a5 5 0 100-10 5 5 0 000 10zm0 2c-4.42 0-8 2.24-8 5v1h16v-1c0-2.76-3.58-5-8-5z"/>
                  </svg>
                </div>
              </button>
              <!-- Reviewed mark: lights up with the count when new titles came out,
                   otherwise a green check that always shows -->
              <span
                v-if="person.reviewed_at && (newCounts[person.id] ?? 0) > 0"
                class="absolute top-1 left-1 h-6 min-w-6 px-1.5 flex items-center justify-center gap-0.5 rounded-full bg-yellow-400 text-black text-xs font-bold shadow ring-2 ring-white animate-pulse pointer-events-none"
                :title="`${newCounts[person.id]} new since you reviewed`"
              >
                {{ newCounts[person.id] }} new
              </span>
              <button
                v-else-if="person.reviewed_at"
                @click="clearReview(person.id)"
                class="absolute top-1 left-1 w-6 h-6 flex items-center justify-center rounded-full bg-green-500 hover:bg-green-600 text-white shadow"
                title="Reviewed · click to unmark"
                aria-label="Unmark reviewed"
              >
                <svg class="w-3.5 h-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M5 13l4 4L19 7"/>
                </svg>
              </button>
              <!-- Not reviewed yet: mark it from here (shows on hover) -->
              <button
                v-else
                @click="markReviewedFromList(person)"
                :disabled="reviewing.has(person.id)"
                class="absolute top-1 left-1 w-6 h-6 flex items-center justify-center rounded-full bg-white/90 hover:bg-green-500 hover:text-white text-gray-700 shadow transition opacity-0 group-hover:opacity-100 focus:opacity-100 disabled:opacity-100"
                title="Mark as reviewed"
                aria-label="Mark as reviewed"
              >
                <svg class="w-3.5 h-3.5" :class="{ 'animate-spin': reviewing.has(person.id) }" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path v-if="reviewing.has(person.id)" stroke-linecap="round" stroke-width="3" d="M12 3a9 9 0 019 9"/>
                  <path v-else stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M5 13l4 4L19 7"/>
                </svg>
              </button>
              <!-- Always visible on touch screens, on hover with a mouse -->
              <button
                @click="askRemove(person)"
                class="absolute top-1 right-1 w-6 h-6 flex items-center justify-center rounded-full bg-black/60 hover:bg-red-600 text-white shadow transition md:opacity-0 md:group-hover:opacity-100 focus:opacity-100"
                :title="`Remove ${person.name}`"
                :aria-label="`Remove ${person.name}`"
              >
                <svg class="w-3.5 h-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M6 18L18 6M6 6l12 12"/>
                </svg>
              </button>
            </div>
            <p class="mt-1 text-xs font-semibold text-gray-800 truncate" :title="person.name">{{ person.name }}</p>
          </div>
        </div>
      </section>
    </div>
  </div>
</template>
