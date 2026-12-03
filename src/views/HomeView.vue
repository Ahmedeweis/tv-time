<script setup lang="ts">
import { ref, computed, watch } from 'vue';
import { useAppState } from '../composables/useAppState';
import PosterActions from '../components/PosterActions.vue';

const {
  activeTab,
  upcomingWatchlist,
  watchedSectionRef,
  jumpToWatched,
  homePageContainerRef,
  watchedReleased,
  groupedWatchedMovies,
  groupedUnwatchedMovies,
  getTvProgressPercent,
  openMediaDetails,
  getDaysUntilRelease,
  TMDB_IMG,
} = useAppState();

// Watched section grouping: by release year (original) or by the month it was marked watched
type WatchedGroupBy = 'release' | 'watched';
const WATCHED_GROUP_BY_KEY = 'watchedGroupBy';
const watchedGroupBy = ref<WatchedGroupBy>(
  localStorage.getItem(WATCHED_GROUP_BY_KEY) === 'watched' ? 'watched' : 'release'
);
watch(watchedGroupBy, (value) => localStorage.setItem(WATCHED_GROUP_BY_KEY, value));

// last_watched_date is stored in UTC; Date shows it in local time
const watchedTime = (date: string | null) => (date ? new Date(date).getTime() : NaN);
const formatWatchedDate = (date: string | null) =>
  date ? new Date(date).toLocaleDateString('en-GB', { day: 'numeric', month: 'short', year: 'numeric' }) : 'Unknown';

// One flat list, most recently watched first (movies without a date go last)
const watchedByDate = computed(() =>
  [...watchedReleased.value].sort((a, b) => {
    const ta = watchedTime(a[1].last_watched_date);
    const tb = watchedTime(b[1].last_watched_date);
    if (Number.isNaN(ta)) return Number.isNaN(tb) ? 0 : 1;
    if (Number.isNaN(tb)) return -1;
    return tb - ta;
  })
);

const watchedBuckets = computed(() =>
  watchedGroupBy.value === 'watched'
    ? [{ label: '', movies: watchedByDate.value }]
    : groupedWatchedMovies.value
);
</script>
<template>
  <div
    ref="homePageContainerRef"
    class="h-screen overflow-y-auto pb-24"
  >
    <!-- Tabs -->
    <div class="flex justify-around items-center mb-6 border-b-2 border-gray-200 pt-5 relative">
      <button
        @click="activeTab = 'upcoming'"
        class="pb-2 px-6 text-xl font-bold transition-colors"
        :class="activeTab === 'upcoming' ? 'text-yellow-400 border-b-4 border-yellow-400' : 'text-gray-400'"
      >
        Upcoming
      </button>
      <button
        @click="activeTab = 'unwatched'"
        class="pb-2 px-6 text-xl font-bold transition-colors"
        :class="activeTab === 'unwatched' ? 'text-yellow-400 border-b-4 border-yellow-400' : 'text-gray-400'"
      >
        Watchlist
      </button>
      <button
        v-if="activeTab === 'unwatched' && groupedWatchedMovies.length > 0"
        @click="jumpToWatched"
        aria-label="Jump to Watched section"
        class="absolute top-20 right-4 z-10 inline-flex items-center gap-2 px-3 py-1.5 rounded-full bg-yellow-400 hover:bg-yellow-500 text-black font-semibold text-xs shadow-md hover:shadow-lg hover:-translate-y-0.5 transition-all duration-200"
      >
        <span>Jump to Watched</span>
        <svg class="w-3.5 h-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M19 14l-7 7m0 0l-7-7m7 7V3"/>
        </svg>
      </button>
    </div>
    <!-- Upcoming Tab Content -->
    <div v-if="activeTab === 'upcoming'">
      <div v-if="upcomingWatchlist.length > 0" class="grid grid-cols-3 sm:grid-cols-5 md:grid-cols-7 lg:grid-cols-10 gap-2">
        <div
          v-for="[media] in upcomingWatchlist"
          :key="media.media_id"
          class="flex flex-col items-center cursor-pointer hover:opacity-80 relative"
          @click="openMediaDetails(media)"
        >
          <div class="relative w-full rounded-lg overflow-hidden">
            <img
              :src="media.poster_path ? `${TMDB_IMG}w185${media.poster_path}` : 'https://via.placeholder.com/200x300?text=No+Image'"
              :alt="media.title"
              class="w-full aspect-[2/3] object-cover"
            />
            <PosterActions :media-id="media.media_id" :release-date="media.release_date" :media-type="media.media_type" :title="media.title" hide-watch />
            <div class="absolute bottom-2 left-2 bg-black/70 text-white px-2 py-1 rounded-md">
              <span class="text-lg font-bold">{{ getDaysUntilRelease(media.release_date) }}</span>
            <br>
              <span class="text-lg ">days</span>
            </div>
          </div>
          <!-- TV Show Progress Bar -->
          <div
            v-if="media.media_type === 'tv' && getTvProgressPercent(media) !== null"
            class="w-full h-1.5 bg-neutral-800 rounded-b-lg overflow-hidden"
          >
            <div
              class="h-full bg-yellow-400 transition-all duration-200"
              :style="{ width: `${getTvProgressPercent(media)}%` }"
            ></div>
          </div>
        </div>
      </div>
      <p v-else class="text-gray-400 text-center">No upcoming items yet.</p>
    </div>
    <!-- Unwatched Tab Content -->
    <div v-else-if="activeTab === 'unwatched'">
      <!-- Unwatched section -->
      <div v-if="groupedUnwatchedMovies.length > 0" class="mb-8">
        <div v-for="bucket in groupedUnwatchedMovies" :key="bucket.label" class="mb-8">
          <h3 class="text-lg font-bold mb-4 border-b-2 border-gray-200 pb-2">{{ bucket.label }}</h3>
          <div class="grid grid-cols-3 sm:grid-cols-5 md:grid-cols-7 lg:grid-cols-10 gap-2">
            <div
              v-for="[media, watchlist] in bucket.movies"
              :key="media.media_id"
              class="flex flex-col items-center cursor-pointer hover:opacity-80 relative"
              @click="openMediaDetails(media)"
            >
              <img
                :src="media.poster_path ? `${TMDB_IMG}w185${media.poster_path}` : 'https://via.placeholder.com/200x300?text=No+Image'"
                :alt="media.title"
                class="w-full aspect-[2/3] object-cover rounded-lg"
              />
              <PosterActions :media-id="media.media_id" :release-date="media.release_date" :media-type="media.media_type" :title="media.title" />
            </div>
          </div>
        </div>
      </div>
      <p v-else-if="groupedWatchedMovies.length === 0" class="text-gray-400 text-center mb-8">No unwatched items yet.</p>
      <!-- Watched section -->
      <div v-if="groupedWatchedMovies.length > 0" ref="watchedSectionRef">
        <h2 class="text-xl font-bold mb-4 border-b-2 border-gray-200 pb-2 text-center">Watched</h2>
        <!-- Group by: release year / watched date -->
        <div class="flex justify-center gap-2 mb-6">
          <button
            v-for="option in ([['release', 'Release year'], ['watched', 'Watched date']] as const)"
            :key="option[0]"
            @click="watchedGroupBy = option[0]"
            class="px-4 py-1.5 rounded-full text-sm font-semibold border transition-colors"
            :class="watchedGroupBy === option[0]
              ? 'bg-yellow-400 border-yellow-400 text-black'
              : 'bg-white border-gray-300 text-gray-500 hover:border-gray-400'"
          >
            {{ option[1] }}
          </button>
        </div>
        <div v-for="bucket in watchedBuckets" :key="bucket.label" class="mb-8">
          <h3 v-if="bucket.label" class="text-lg font-bold mb-4 border-b-2 border-gray-200 pb-2">{{ bucket.label }}</h3>
          <div class="grid grid-cols-3 sm:grid-cols-5 md:grid-cols-7 lg:grid-cols-10 gap-2">
            <div
              v-for="[media, watchlist] in bucket.movies"
              :key="media.media_id"
              class="flex flex-col items-center cursor-pointer relative"
              :title="`${media.title} — watched ${formatWatchedDate(watchlist.last_watched_date)}`"
              @click="openMediaDetails(media)"
            >
              <img
                :src="media.poster_path ? `${TMDB_IMG}w185${media.poster_path}` : 'https://via.placeholder.com/200x300?text=No+Image'"
                :alt="media.title"
                class="w-full aspect-[2/3] object-cover rounded-lg"
              />
              <PosterActions :media-id="media.media_id" :release-date="media.release_date" :media-type="media.media_type" :title="media.title" hide-watch />
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
