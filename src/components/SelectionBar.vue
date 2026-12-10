<script setup lang="ts">
import { ref, watch } from 'vue';
import { useAppState } from '../composables/useAppState';
import SelectionPosters from './SelectionPosters.vue';

const postersOpen = ref(false);

const {
  selectedMovies,
  selectionStatus,
  removeSelectedMovie,
  clearMovieSelection,
  saveSelectionToFile,
} = useAppState();

const listOpen = ref(false);
watch(() => selectedMovies.value.length, (count) => {
  if (count === 0) listOpen.value = false;
});
</script>
<template>
  <!-- Sits above the bottom nav and the details page's add/remove button -->
  <div
    v-if="selectedMovies.length > 0 || selectionStatus"
    class="fixed bottom-36 left-1/2 -translate-x-1/2 z-[55] w-[28rem] max-w-[90vw] bg-gray-900 text-white rounded-2xl shadow-xl overflow-hidden"
  >
    <ul v-if="listOpen" class="max-h-64 overflow-y-auto border-b border-white/10 py-1">
      <li
        v-for="movie in selectedMovies"
        :key="movie.mediaId"
        class="flex items-center gap-2 px-4 py-1.5 text-sm"
      >
        <span class="flex-1 truncate" :title="movie.title">
          {{ movie.title }}<span v-if="movie.year" class="text-white/60"> ({{ movie.year }})</span>
        </span>
        <button
          @click="removeSelectedMovie(movie.mediaId)"
          :aria-label="`Remove ${movie.title}`"
          class="p-1 rounded-full text-white/60 hover:text-white hover:bg-white/10"
        >
          <svg class="w-3.5 h-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <line x1="18" y1="6" x2="6" y2="18" stroke-width="2.5"/>
            <line x1="6" y1="6" x2="18" y2="18" stroke-width="2.5"/>
          </svg>
        </button>
      </li>
    </ul>
    <p v-if="selectionStatus" class="px-4 py-2 text-sm text-yellow-300">{{ selectionStatus }}</p>
    <div v-if="selectedMovies.length > 0" class="flex items-center gap-2 px-3 py-2">
      <button
        @click="listOpen = !listOpen"
        class="flex-1 flex items-center gap-1 px-2 py-1 text-left text-sm font-semibold rounded-lg hover:bg-white/10"
      >
        {{ selectedMovies.length }} selected
        <svg :class="['w-4 h-4 transition-transform', listOpen ? 'rotate-180' : '']" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M5 15l7-7 7 7"/>
        </svg>
      </button>
      <button @click="clearMovieSelection" class="px-3 py-1 text-sm font-semibold rounded-lg hover:bg-white/10">Clear</button>
      <button @click="postersOpen = true" class="px-3 py-1 text-sm font-semibold rounded-lg bg-white/10 hover:bg-white/20">Posters</button>
      <button @click="saveSelectionToFile" class="px-3 py-1 text-sm font-semibold rounded-lg bg-yellow-400 hover:bg-yellow-500 text-black">Save as text</button>
    </div>
  </div>
  <SelectionPosters v-if="postersOpen && selectedMovies.length > 0" @close="postersOpen = false" />
</template>
