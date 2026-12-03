<script setup lang="ts">
import { useAppState } from '../composables/useAppState';

const {
  showsPageContainerRef,
  activeShowsTab,
  upcomingEpisodes,
  isLoadingNextEpisodes,
  getWatchlistEntry,
  getTvProgressPercent,
  showsDone,
  sortedWatchNextEpisodes,
  sortedHaventStartedEpisodes,
  openMediaDetails,
  TMDB_IMG,
} = useAppState();
</script>
<template>
  <div
    ref="showsPageContainerRef"
    class="h-screen overflow-y-auto pb-24"
  >
    <div class="flex border-b-2 border-gray-200 mb-6 pt-4">
      <button
        @click="activeShowsTab = 'watchlist'"
        class="pb-2 px-6 text-center font-bold w-1/2 transition-colors"
        :class="activeShowsTab === 'watchlist' ? 'text-black border-b-4 border-black' : 'text-gray-400'"
      >
        WATCH LIST
      </button>
      <button
        @click="activeShowsTab = 'upcoming'"
        class="pb-2 px-6 text-center font-bold w-1/2 transition-colors"
        :class="activeShowsTab === 'upcoming' ? 'text-black border-b-4 border-black' : 'text-gray-400'"
      >
        UPCOMING
      </button>
    </div>
    <div v-if="activeShowsTab === 'watchlist'">
      <!-- Watch Next section -->
      <div class="mb-8 text-center">
        <h2 class="text-sm font-bold bg-gray-400 text-white rounded-full px-4 py-1 inline-block mb-4 mx-auto block w-max">WATCH LIST</h2>
        <div v-if="sortedWatchNextEpisodes.length > 0" class="grid grid-cols-3 sm:grid-cols-5 md:grid-cols-7 lg:grid-cols-10 gap-2">
          <div
            v-for="ep in sortedWatchNextEpisodes"
            :key="`${ep.media_id}-${ep.season_number}-${ep.episode_number}`"
            class="flex flex-col items-center cursor-pointer relative"
            @click="openMediaDetails({ id: ep.media_id, media_type: 'tv', title: ep.title, poster_path: ep.poster_path }, 'tv')"
          >
            <template v-if="getWatchlistEntry(ep.media_id)">
              <div class="relative w-full rounded-lg overflow-hidden">
                <img
                  :src="ep.poster_path ? `${TMDB_IMG}w185${ep.poster_path}` : 'https://via.placeholder.com/200x300?text=No+Image'"
                  :alt="ep.title"
                  class="w-full aspect-[2/3] object-cover"
                />
              </div>
              <!-- TV Show Progress Bar -->
              <div
                v-if="getTvProgressPercent((getWatchlistEntry(ep.media_id) as [any, any])[0]) !== null"
                class="w-full h-1.5 bg-neutral-800 rounded-b-lg overflow-hidden"
              >
                <div
                  class="h-full bg-yellow-400 transition-all duration-200"
                  :style="{ width: `${getTvProgressPercent((getWatchlistEntry(ep.media_id) as [any, any])[0])}%` }"
                ></div>
              </div>
            </template>
            <img
              v-else
              :src="ep.poster_path ? `${TMDB_IMG}w185${ep.poster_path}` : 'https://via.placeholder.com/200x300?text=No+Image'"
              :alt="ep.title"
              class="w-full aspect-[2/3] object-cover rounded-lg"
            />
          </div>
        </div>
        <p v-else class="text-gray-400 text-center mb-8">No shows in progress.</p>
      </div>
      <!-- Haven't Started section -->
      <div class="text-center">
        <h2 class="text-sm font-bold bg-gray-400 text-white rounded-full px-4 py-1 inline-block mb-4 mx-auto block w-max">HAVEN'T STARTED</h2>
        <div v-if="sortedHaventStartedEpisodes.length > 0" class="grid grid-cols-3 sm:grid-cols-5 md:grid-cols-7 lg:grid-cols-10 gap-2">
          <div
            v-for="ep in sortedHaventStartedEpisodes"
            :key="ep.media_id"
            class="flex flex-col items-center cursor-pointer relative"
            @click="openMediaDetails({ id: ep.media_id, media_type: 'tv', title: ep.title, poster_path: ep.poster_path }, 'tv')"
          >
            <template v-if="getWatchlistEntry(ep.media_id)">
              <div class="relative w-full rounded-lg overflow-hidden">
                <img
                  :src="ep.poster_path ? `${TMDB_IMG}w185${ep.poster_path}` : 'https://via.placeholder.com/200x300?text=No+Image'"
                  :alt="ep.title"
                  class="w-full aspect-[2/3] object-cover"
                />
              </div>
              <!-- TV Show Progress Bar -->
              <div
                v-if="getTvProgressPercent((getWatchlistEntry(ep.media_id) as [any, any])[0]) !== null"
                class="w-full h-1.5 bg-neutral-800 rounded-b-lg overflow-hidden"
              >
                <div
                  class="h-full bg-yellow-400 transition-all duration-200"
                  :style="{ width: `${getTvProgressPercent((getWatchlistEntry(ep.media_id) as [any, any])[0])}%` }"
                ></div>
              </div>
            </template>
            <img
              v-else
              :src="ep.poster_path ? `${TMDB_IMG}w185${ep.poster_path}` : 'https://via.placeholder.com/200x300?text=No+Image'"
              :alt="ep.title"
              class="w-full aspect-[2/3] object-cover rounded-lg"
            />
          </div>
        </div>
        <p v-else class="text-gray-400 text-center mb-8">No shows to start.</p>
      </div>
      <!-- Done section -->
      <div class="mt-8 text-center">
        <h2 class="text-sm font-bold bg-green-500 text-white rounded-full px-4 py-1 inline-block mb-4 mx-auto block w-max">DONE</h2>
        <div v-if="isLoadingNextEpisodes" class="grid grid-cols-3 sm:grid-cols-5 md:grid-cols-7 lg:grid-cols-10 gap-2">
          <div v-for="n in 6" :key="n" class="aspect-[2/3] rounded-lg bg-gray-200 animate-pulse"></div>
        </div>
        <div v-else-if="showsDone.length > 0" class="grid grid-cols-3 sm:grid-cols-5 md:grid-cols-7 lg:grid-cols-10 gap-2">
          <div
            v-for="[media] in showsDone"
            :key="media.media_id"
            class="flex flex-col items-center cursor-pointer relative"
            @click="openMediaDetails(media, 'tv')"
          >
            <div class="relative w-full rounded-lg overflow-hidden">
              <img
                :src="media.poster_path ? `${TMDB_IMG}w185${media.poster_path}` : 'https://via.placeholder.com/200x300?text=No+Image'"
                :alt="media.title"
                class="w-full aspect-[2/3] object-cover"
              />
              <!-- Green checkmark overlay -->
              <div class="absolute inset-0 bg-green-500/20 flex items-center justify-center">
                <div class="w-7 h-7 bg-green-500 rounded-full flex items-center justify-center shadow-lg">
                  <svg class="w-4 h-4 text-white" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M5 13l4 4L19 7"/>
                  </svg>
                </div>
              </div>
            </div>
            <!-- TV Show Progress Bar (always 100% since done) -->
            <div
              v-if="getTvProgressPercent(media) !== null"
              class="w-full h-1.5 bg-neutral-800 rounded-b-lg overflow-hidden"
            >
              <div
                class="h-full bg-yellow-400 transition-all duration-200"
                :style="{ width: `${getTvProgressPercent(media)}%` }"
              ></div>
            </div>
          </div>
        </div>
        <p v-else class="text-gray-400 text-center mb-8">No finished shows yet.</p>
      </div>
    </div>
    <div v-else-if="activeShowsTab === 'upcoming'">
      <div v-if="upcomingEpisodes.length > 0" class="grid grid-cols-3 sm:grid-cols-5 md:grid-cols-7 lg:grid-cols-10 gap-2">
        <div
          v-for="ep in upcomingEpisodes"
          :key="`${ep.media_id}-${ep.season_number}-${ep.episode_number}`"
          class="flex flex-col items-center cursor-pointer relative"
          @click="openMediaDetails({ id: ep.media_id, media_type: 'tv', title: ep.title }, 'tv')"
        >
          <template v-if="getWatchlistEntry(ep.media_id)">
            <div class="relative w-full rounded-lg overflow-hidden">
              <img
                :src="ep.still_path ? `${TMDB_IMG}w185${ep.still_path}` : (ep.poster_path ? `${TMDB_IMG}w185${ep.poster_path}` : 'https://via.placeholder.com/200x300?text=No+Image')"
                :alt="ep.episode_name"
                class="w-full aspect-[2/3] object-cover"
              />
              <div class="absolute bottom-2 left-2 bg-black/70 text-white px-2 py-1 rounded-md">
                <span class="text-lg font-bold">{{ ep.days_until }}</span>
              <br>
                <span class="text-lg ">days</span>
              </div>
            </div>
            <!-- TV Show Progress Bar -->
            <div
              v-if="getTvProgressPercent((getWatchlistEntry(ep.media_id) as [any, any])[0]) !== null"
              class="w-full h-1.5 bg-neutral-800 rounded-b-lg overflow-hidden"
            >
              <div
                class="h-full bg-yellow-400 transition-all duration-200"
                :style="{ width: `${getTvProgressPercent((getWatchlistEntry(ep.media_id) as [any, any])[0])}%` }"
              ></div>
            </div>
          </template>
          <template v-else>
            <div class="relative w-full">
              <img
                :src="ep.still_path ? `${TMDB_IMG}w185${ep.still_path}` : (ep.poster_path ? `${TMDB_IMG}w185${ep.poster_path}` : 'https://via.placeholder.com/200x300?text=No+Image')"
                :alt="ep.episode_name"
                class="w-full aspect-[2/3] object-cover rounded-lg"
              />
              <div class="absolute bottom-2 left-2 bg-black/70 text-white px-2 py-1 rounded-md">
                <span class="text-lg font-bold">{{ ep.days_until }}</span>
              <br>
                <span class="text-lg ">days</span>
              </div>
            </div>
          </template>
          <p class="text-xs text-gray-600 mt-1 text-center line-clamp-2">{{ ep.title }}</p>
          <p class="text-xs text-gray-500 text-center">S{{ ep.season_number }} E{{ ep.episode_number }}</p>
        </div>
      </div>
      <p v-else class="text-gray-400 text-center mb-8">No upcoming episodes.</p>
    </div>
  </div>
</template>
