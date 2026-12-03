<script setup lang="ts">
import { computed } from 'vue';
import { useAppState } from '../composables/useAppState';
import FavoriteBadge from '../components/FavoriteBadge.vue';
import PosterActions from '../components/PosterActions.vue';

const {
  downloadedMovies,
  selectedCollection,
  collectionPageContainerRef,
  profileAllShows,
  profileWatchedMovies,
  favoriteShows,
  favoriteMovies,
  getShowStatus,
  openMediaDetails,
  navigateToPage,
  TMDB_IMG,
} = useAppState();

interface CollectionItem {
  key: number;
  title: string;
  poster_path: string | null;
  status?: 'not_started' | 'watching' | 'finished';
  favorite?: boolean;
  movieId?: number;
  release_date?: string | null;
  open: () => void;
}

const titles: Record<string, string> = {
  'shows': 'Shows',
  'favorite-shows': 'Favorite shows',
  'movies': 'Movies',
  'favorite-movies': 'Favorite movies',
  'downloaded': 'Downloaded',
};
const title = computed(() => titles[selectedCollection.value ?? ''] ?? '');

// Same click behaviour as the matching row on the profile page
const items = computed<CollectionItem[]>(() => {
  switch (selectedCollection.value) {
    case 'shows':
      return profileAllShows.value.map(([media, wl]) => ({
        key: media.media_id,
        title: media.title,
        poster_path: media.poster_path,
        status: getShowStatus(media, wl),
        open: () => openMediaDetails(media, 'tv'),
      }));
    case 'movies': {
      const favoriteIds = new Set(favoriteMovies.value.map(item => item.media_id));
      return profileWatchedMovies.value.map(([media]) => ({
        key: media.media_id,
        title: media.title,
        poster_path: media.poster_path,
        favorite: favoriteIds.has(media.media_id),
        movieId: media.media_id,
        release_date: media.release_date,
        open: () => openMediaDetails(media),
      }));
    }
    case 'favorite-shows':
      return favoriteShows.value.map((item) => ({
        key: item.media_id,
        title: item.title,
        poster_path: item.poster_path,
        open: () => openMediaDetails({ id: item.media_id, media_type: 'tv', title: item.title, poster_path: item.poster_path }, 'tv'),
      }));
    case 'favorite-movies':
      return favoriteMovies.value.map((item) => ({
        key: item.media_id,
        title: item.title,
        poster_path: item.poster_path,
        movieId: item.media_id,
        release_date: item.release_date,
        open: () => openMediaDetails({ id: item.media_id, media_type: 'movie', title: item.title, poster_path: item.poster_path }, 'movie'),
      }));
    case 'downloaded':
      return downloadedMovies.value.map((media) => ({
        key: media.media_id,
        title: media.title,
        poster_path: media.poster_path,
        movieId: media.media_id,
        release_date: media.release_date,
        open: () => openMediaDetails(media),
      }));
    default:
      return [];
  }
});
</script>
<template>
  <div
    ref="collectionPageContainerRef"
    class="-mx-6 h-screen overflow-y-auto pb-24"
  >
    <div class="px-6 pt-4 pb-4 border-b border-gray-200 flex items-center gap-4">
      <button @click="navigateToPage('profile')" class="p-2 hover:bg-gray-100 rounded-full">
        <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15 19l-7-7 7-7"/>
        </svg>
      </button>
      <h1 class="text-xl font-bold flex-1">{{ title }}</h1>
      <span class="text-sm text-gray-500">{{ items.length }} items</span>
    </div>
    <div class="px-6 py-4">
      <div v-if="items.length > 0" class="grid grid-cols-3 sm:grid-cols-5 md:grid-cols-7 lg:grid-cols-10 gap-3">
        <div
          v-for="item in items"
          :key="item.key"
          class="cursor-pointer group"
          @click="item.open()"
        >
          <div class="relative">
            <img
              :src="item.poster_path ? `${TMDB_IMG}w185${item.poster_path}` : 'https://via.placeholder.com/200x300?text=No+Image'"
              :alt="item.title"
              class="w-full aspect-[2/3] object-cover rounded-md bg-gray-200 group-hover:opacity-90 transition-opacity"
            />
            <!-- Status badge (shows only) -->
            <span
              v-if="item.status"
              class="absolute top-1 right-1 text-[9px] font-bold px-1.5 py-0.5 rounded-full shadow"
              :class="{
                'bg-gray-500 text-white': item.status === 'not_started',
                'bg-yellow-400 text-black': item.status === 'watching',
                'bg-green-500 text-white': item.status === 'finished',
              }"
            >
              {{ item.status === 'not_started' ? 'New' : item.status === 'watching' ? 'Watching' : 'Done' }}
            </span>
            <PosterActions v-if="item.movieId" :media-id="item.movieId" :release-date="item.release_date" :title="item.title" :hide-watch="selectedCollection === 'movies'" />
            <FavoriteBadge v-if="item.favorite" />
          </div>
          <p class="mt-1 text-xs font-medium text-gray-800 truncate">{{ item.title }}</p>
        </div>
      </div>
      <div v-else class="text-center text-gray-400 py-10">
        <p>Nothing here yet.</p>
      </div>
    </div>
  </div>
</template>
