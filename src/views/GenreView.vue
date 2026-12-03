<script setup lang="ts">
import { ref, computed, onMounted } from 'vue';
import { useAppState } from '../composables/useAppState';
import PosterActions from '../components/PosterActions.vue';
import { genreAr } from '../genreNames';

const { selectedGenre, goBackFromGenre, openMediaDetails, invoke, TMDB_IMG } = useAppState();

interface GenreItem {
  media_id: number;
  title: string;
  poster_path: string | null;
  media_type: string;
  release_date: string | null;
}

const items = ref<GenreItem[]>([]);
const loading = ref(true);
const typeFilter = ref<'all' | 'movie' | 'tv'>('all');

const movies = computed(() => items.value.filter(i => i.media_type !== 'tv'));
const shows = computed(() => items.value.filter(i => i.media_type === 'tv'));
const visible = computed(() =>
  typeFilter.value === 'movie' ? movies.value : typeFilter.value === 'tv' ? shows.value : items.value
);

onMounted(async () => {
  try {
    items.value = (await invoke('get_library_by_genre', { genre: selectedGenre.value })) as GenreItem[];
  } catch (e) {
    console.error('Load genre failed:', e);
  } finally {
    loading.value = false;
  }
});
</script>
<template>
  <div class="-mx-6 h-screen overflow-y-auto pb-24">
    <div class="px-3 md:px-6 pt-4 pb-4 border-b border-gray-200 flex flex-wrap items-center gap-2 md:gap-4">
      <button @click="goBackFromGenre" class="p-2 hover:bg-gray-100 rounded-full">
        <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15 19l-7-7 7-7"/>
        </svg>
      </button>
      <div class="flex-1 min-w-0">
        <h1 class="text-xl font-bold truncate">{{ genreAr(selectedGenre) }}</h1>
        <p class="text-xs text-gray-500">From your library · newest first</p>
      </div>
      <div class="flex gap-1">
        <button
          v-for="f in ([['all', 'All', items.length], ['movie', 'Movies', movies.length], ['tv', 'TV', shows.length]] as const)"
          :key="f[0]"
          @click="typeFilter = f[0]"
          :class="[
            'px-3 py-1.5 rounded-full text-sm font-semibold',
            typeFilter === f[0] ? 'bg-gray-900 text-white' : 'bg-gray-100 text-gray-700 hover:bg-gray-200'
          ]"
        >
          {{ f[1] }} <span class="opacity-60">{{ f[2] }}</span>
        </button>
      </div>
    </div>
    <div class="px-3 md:px-6 py-4">
      <p v-if="loading" class="text-center text-gray-400 py-10">Loading…</p>
      <div v-else-if="visible.length" class="grid grid-cols-3 sm:grid-cols-5 md:grid-cols-7 lg:grid-cols-10 gap-3">
        <div
          v-for="item in visible"
          :key="item.media_id"
          class="cursor-pointer relative"
          @click="openMediaDetails({ id: item.media_id, media_type: item.media_type, title: item.title, poster_path: item.poster_path }, item.media_type)"
        >
          <img
            :src="item.poster_path ? `${TMDB_IMG}w185${item.poster_path}` : 'https://via.placeholder.com/200x300?text=No+Image'"
            :alt="item.title"
            class="w-full aspect-[2/3] object-cover rounded-xl"
          />
          <PosterActions :media-id="item.media_id" :release-date="item.release_date" :media-type="item.media_type" :title="item.title" below />
        </div>
      </div>
      <p v-else class="text-center text-gray-400 py-10">Nothing here yet.</p>
    </div>
  </div>
</template>
