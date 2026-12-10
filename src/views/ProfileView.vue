<script setup lang="ts">
import { useAppState } from '../composables/useAppState';
import { computed, onMounted } from 'vue';
import { useFavoritePeople } from '../composables/useFavoritePeople';
import ScrollRow from '../components/ScrollRow.vue';
import FavoriteBadge from '../components/FavoriteBadge.vue';
import PosterActions from '../components/PosterActions.vue';
import SyncSettings from '../components/SyncSettings.vue';
import AppUpdate from '../components/AppUpdate.vue';

const {
  downloadedMovies,
  currentPage,
  profilePageContainerRef,
  isLoadingNextEpisodes,
  getTimeBreakdown,
  formatNumberExact,
  showImportConfirm,
  backupStatus,
  isExporting,
  isImporting,
  stats,
  favoriteShows,
  favoriteMovies,
  profileWatchedMovies,
  profileAllShows,
  getShowStatus,
  userProfile,
  isEditingProfileName,
  profileNameDraft,
  avatarFileInput,
  coverFileInput,
  openMediaDetails,
  userLists,
  listPreviewItems,
  viewList,
  openFavoritePeople,
  openCollection,
  handleExportBackup,
  startEditProfileName,
  saveProfileName,
  cancelEditProfileName,
  onAvatarSelected,
  onCoverSelected,
  TMDB_IMG,
} = useAppState();

// Movie ids only (TMDB movie and tv ids can overlap)
const favoriteMovieIds = computed(() => new Set(favoriteMovies.value.map(item => item.media_id)));

// Favorite actors: first tile in the Lists row
const {
  people: favoritePeople,
  load: loadFavoritePeople,
  reset: resetActorsSearch,
  totalWithNew: actorsWithNew,
  checkUpdates: checkActorUpdates,
} = useFavoritePeople();
onMounted(async () => {
  await loadFavoritePeople();
  checkActorUpdates();
});
const openActors = () => {
  resetActorsSearch();
  openFavoritePeople();
};
</script>
<template>
  <div
    ref="profilePageContainerRef"
    class="-mx-6 h-screen overflow-y-auto pb-24"
  >
    <input
      ref="avatarFileInput"
      type="file"
      accept="image/*"
      class="hidden"
      @change="onAvatarSelected"
    />
    <input
      ref="coverFileInput"
      type="file"
      accept="image/*"
      class="hidden"
      @change="onCoverSelected"
    />
    <!-- Cover + identity -->
    <div class="relative mb-2">
      <div
        class="relative h-44 bg-[#2a2a2a] overflow-hidden"
        :style="userProfile.cover_data_url
          ? { backgroundImage: `url(${userProfile.cover_data_url})`, backgroundSize: 'cover', backgroundPosition: 'center' }
          : undefined"
      >
        <div class="absolute inset-0 bg-black/25 pointer-events-none"></div>
        <div class="relative z-10 flex items-center justify-between px-6 py-4">
          <button class="w-10 h-10 rounded-full bg-yellow-400 flex items-center justify-center" type="button" aria-label="Notifications">
            <svg class="w-5 h-5 text-black" fill="currentColor" viewBox="0 0 24 24">
              <path d="M12 22c1.1 0 2-.9 2-2h-4a2 2 0 0 0 2 2zm6-6v-5c0-3.07-1.64-5.64-4.5-6.32V4a1.5 1.5 0 0 0-3 0v.68C7.63 5.36 6 7.92 6 11v5l-2 2v1h16v-1l-2-2z"/>
            </svg>
          </button>
          <div class="flex items-center gap-2">
            <button
              type="button"
              class="w-9 h-9 rounded-full bg-black/50 text-white flex items-center justify-center hover:bg-black/70"
              aria-label="Change cover photo"
              @click="coverFileInput?.click()"
            >
              <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M3 7h3l2-3h8l2 3h3v12H3V7z"/>
                <circle cx="12" cy="13" r="3.5" stroke-width="2"/>
              </svg>
            </button>
            <button class="p-2 text-white" type="button" aria-label="Menu">
              <svg class="w-6 h-6" fill="currentColor" viewBox="0 0 24 24">
                <circle cx="5" cy="12" r="2"/>
                <circle cx="12" cy="12" r="2"/>
                <circle cx="19" cy="12" r="2"/>
              </svg>
            </button>
          </div>
        </div>
      </div>
      <div class="px-6 -mt-10 relative z-10">
        <div class="flex items-end gap-3">
          <div class="relative">
            <div class="w-24 h-24 rounded-full bg-gray-300 border-4 border-white overflow-hidden flex items-center justify-center">
              <img
                v-if="userProfile.avatar_data_url"
                :src="userProfile.avatar_data_url"
                alt="Profile"
                class="w-full h-full object-cover"
              />
              <svg v-else class="w-14 h-14 text-gray-500" fill="currentColor" viewBox="0 0 24 24">
                <path d="M12 12c2.7 0 4.8-2.1 4.8-4.8S14.7 2.4 12 2.4 7.2 4.5 7.2 7.2 9.3 12 12 12zm0 2.4c-3.2 0-9.6 1.6-9.6 4.8V22h19.2v-2.8c0-3.2-6.4-4.8-9.6-4.8z"/>
              </svg>
            </div>
            <button
              type="button"
              class="absolute bottom-0 right-0 w-8 h-8 rounded-full bg-yellow-400 text-black flex items-center justify-center border-2 border-white shadow"
              aria-label="Change profile photo"
              @click="avatarFileInput?.click()"
            >
              <svg class="w-3.5 h-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M3 7h3l2-3h8l2 3h3v12H3V7z"/>
                <circle cx="12" cy="13" r="3.5" stroke-width="2"/>
              </svg>
            </button>
          </div>
          <button
            type="button"
            class="mb-2 px-4 py-1.5 rounded-full border border-gray-800 bg-[#2a2a2a] text-white text-xs font-bold tracking-wide"
            @click="startEditProfileName"
          >
            EDIT
          </button>
        </div>
        <div class="mt-3 mb-4">
          <div v-if="isEditingProfileName" class="flex items-center gap-2">
            <input
              v-model="profileNameDraft"
              type="text"
              maxlength="40"
              placeholder="Your name"
              class="flex-1 border border-gray-300 rounded-lg px-3 py-2 text-lg font-bold focus:outline-none focus:ring-2 focus:ring-yellow-400"
              @keyup.enter="saveProfileName"
              @keyup.escape="cancelEditProfileName"
            />
            <button type="button" class="px-3 py-2 bg-yellow-400 rounded-lg font-semibold text-sm" @click="saveProfileName">Save</button>
            <button type="button" class="px-3 py-2 text-gray-500 text-sm" @click="cancelEditProfileName">Cancel</button>
          </div>
          <h1 v-else class="text-2xl font-bold">{{ userProfile.name || 'Your name' }}</h1>
        </div>
      </div>
    </div>
    <!-- Social counts (static) -->
    <div class="grid grid-cols-3 border-y border-gray-200 bg-white mb-6">
      <div class="py-3 text-center border-r border-gray-200">
        <p class="font-bold text-lg leading-none">...</p>
        <p class="text-xs text-gray-500 mt-1">following</p>
      </div>
      <div class="py-3 text-center border-r border-gray-200">
        <p class="font-bold text-lg leading-none">...</p>
        <p class="text-xs text-gray-500 mt-1">followers</p>
      </div>
      <div class="py-3 text-center">
        <p class="font-bold text-lg leading-none">...</p>
        <p class="text-xs text-gray-500 mt-1">comments</p>
      </div>
    </div>
    <div class="px-6 pb-8 space-y-8">
      <!-- Stats -->
      <section>
        <div class="flex items-center justify-between mb-6">
          <h2 class="text-2xl font-bold text-white">Stats</h2>
        </div>
        <!-- Top Row: 4 Cards -->
        <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4 mb-4">
          <!-- Card 1: TV TIME -->
          <div class="relative bg-white text-neutral-900 shadow-md rounded-xl p-5 overflow-hidden">
            <div class="absolute top-0 left-0 right-0 h-0.5 bg-yellow-400"></div>
            <div class="flex items-center gap-2 mb-6">
              <span class="w-2 h-2 rounded-full bg-yellow-400 inline-block"></span>
              <h3 class="text-sm font-bold uppercase tracking-wider text-neutral-700">TV Time</h3>
            </div>
            <div class="grid grid-cols-3 gap-2 mb-3">
              <div class="text-center">
                <p class="text-4xl font-black text-neutral-900 leading-none">
                  {{ getTimeBreakdown(stats?.total_tv_watch_time_minutes || 0).months }}
                </p>
                <p class="text-xs text-neutral-500 mt-2 font-semibold">Months</p>
              </div>
              <div class="text-center border-x border-neutral-200">
                <p class="text-4xl font-black text-neutral-900 leading-none">
                  {{ getTimeBreakdown(stats?.total_tv_watch_time_minutes || 0).days }}
                </p>
                <p class="text-xs text-neutral-500 mt-2 font-semibold">Days</p>
              </div>
              <div class="text-center">
                <p class="text-4xl font-black text-neutral-900 leading-none">
                  {{ getTimeBreakdown(stats?.total_tv_watch_time_minutes || 0).hours }}
                </p>
                <p class="text-xs text-neutral-500 mt-2 font-semibold">Hours</p>
              </div>
            </div>
          </div>
          <!-- Card 2: EPISODES WATCHED -->
          <div class="relative bg-white text-neutral-900 shadow-md rounded-xl p-5 overflow-hidden">
            <div class="absolute top-0 left-0 right-0 h-0.5 bg-yellow-400"></div>
            <div class="flex items-center gap-2 mb-6">
              <span class="w-2 h-2 rounded-full bg-yellow-400 inline-block"></span>
              <h3 class="text-sm font-bold uppercase tracking-wider text-neutral-700">Episodes Watched</h3>
            </div>
            <div class="flex items-end justify-start">
              <p class="text-6xl font-black text-neutral-900 leading-none">
                {{ formatNumberExact(stats?.total_watched_episodes || 0) }}
              </p>
            </div>
          </div>
          <!-- Card 3: MOVIE TIME -->
          <div class="relative bg-white text-neutral-900 shadow-md rounded-xl p-5 overflow-hidden">
            <div class="absolute top-0 left-0 right-0 h-0.5 bg-yellow-400"></div>
            <div class="flex items-center gap-2 mb-6">
              <span class="w-2 h-2 rounded-full bg-yellow-400 inline-block"></span>
              <h3 class="text-sm font-bold uppercase tracking-wider text-neutral-700">Movie Time</h3>
            </div>
            <div class="grid grid-cols-3 gap-2 mb-3">
              <div class="text-center">
                <p class="text-4xl font-black text-neutral-900 leading-none">
                  {{ getTimeBreakdown(stats?.total_movie_watch_time_minutes || 0).months }}
                </p>
                <p class="text-xs text-neutral-500 mt-2 font-semibold">Months</p>
              </div>
              <div class="text-center border-x border-neutral-200">
                <p class="text-4xl font-black text-neutral-900 leading-none">
                  {{ getTimeBreakdown(stats?.total_movie_watch_time_minutes || 0).days }}
                </p>
                <p class="text-xs text-neutral-500 mt-2 font-semibold">Days</p>
              </div>
              <div class="text-center">
                <p class="text-4xl font-black text-neutral-900 leading-none">
                  {{ getTimeBreakdown(stats?.total_movie_watch_time_minutes || 0).hours }}
                </p>
                <p class="text-xs text-neutral-500 mt-2 font-semibold">Hours</p>
              </div>
            </div>
          </div>
          <!-- Card 4: MOVIES WATCHED -->
          <div class="relative bg-white text-neutral-900 shadow-md rounded-xl p-5 overflow-hidden">
            <div class="absolute top-0 left-0 right-0 h-0.5 bg-yellow-400"></div>
            <div class="flex items-center gap-2 mb-6">
              <span class="w-2 h-2 rounded-full bg-yellow-400 inline-block"></span>
              <h3 class="text-sm font-bold uppercase tracking-wider text-neutral-700">Movies Watched</h3>
            </div>
            <div class="flex items-end justify-start">
              <p class="text-6xl font-black text-neutral-900 leading-none">
                {{ formatNumberExact(stats?.total_watched_movies || 0) }}
              </p>
            </div>
          </div>
        </div>
        <!-- Bottom Row: 2 Cards -->
        <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
          <!-- Card 5: MOVIES IN WATCHLIST -->
          <div class="relative bg-white text-neutral-900 shadow-md rounded-xl p-5 overflow-hidden">
            <div class="absolute top-0 left-0 right-0 h-0.5 bg-yellow-400"></div>
            <div class="flex items-center gap-2 mb-6">
              <span class="w-2 h-2 rounded-full bg-yellow-400 inline-block"></span>
              <h3 class="text-sm font-bold uppercase tracking-wider text-neutral-700">Movies in Watchlist</h3>
            </div>
            <div class="flex items-end justify-start">
              <p class="text-6xl font-black text-neutral-900 leading-none">
                {{ formatNumberExact(stats?.total_watchlist_movies || 0) }}
              </p>
            </div>
          </div>
          <!-- Card 6: SHOWS IN WATCHLIST -->
          <div class="relative bg-white text-neutral-900 shadow-md rounded-xl p-5 overflow-hidden">
            <div class="absolute top-0 left-0 right-0 h-0.5 bg-yellow-400"></div>
            <div class="flex items-center gap-2 mb-6">
              <span class="w-2 h-2 rounded-full bg-yellow-400 inline-block"></span>
              <h3 class="text-sm font-bold uppercase tracking-wider text-neutral-700">Shows in Watchlist</h3>
            </div>
            <div class="flex items-end justify-start">
              <p class="text-6xl font-black text-neutral-900 leading-none">
                {{ formatNumberExact(stats?.total_watchlist_shows || 0) }}
              </p>
            </div>
          </div>
        </div>
      </section>
      <!-- Backup & Restore -->
      <section class="border border-gray-200 rounded-3xl p-6 bg-white shadow-sm">
        <div class="flex items-center gap-3 mb-4">
          <div class="w-10 h-10 rounded-full bg-blue-50 flex items-center justify-center text-blue-600">
            <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 15v2m-6 4h12a2 2 0 002-2v-6a2 2 0 00-2-2H6a2 2 0 00-2 2v6a2 2 0 002 2zm10-10V7a4 4 0 00-8 0v4h8z"/>
            </svg>
          </div>
          <div>
            <h2 class="text-xl font-bold text-gray-800">Backup & Data</h2>
            <p class="text-xs text-gray-500">Save and restore your watchlist and favorites</p>
          </div>
        </div>
        <div class="grid grid-cols-2 gap-4">
          <button
            type="button"
            class="flex flex-col items-center justify-center p-4 border border-blue-100 bg-blue-50/30 hover:bg-blue-50 hover:border-blue-300 rounded-2xl transition-all duration-200 group cursor-pointer"
            :disabled="isExporting || isImporting"
            @click="handleExportBackup"
          >
            <svg v-if="isExporting" class="w-8 h-8 text-blue-600 animate-spin mb-2" fill="none" viewBox="0 0 24 24">
              <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"></circle>
              <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"></path>
            </svg>
            <svg v-else class="w-8 h-8 text-blue-600 group-hover:scale-110 transition-transform mb-2" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-4l-4 4m0 0l-4-4m4 4V4"/>
            </svg>
            <span class="font-semibold text-sm text-blue-900">Export Data</span>
            <span class="text-[10px] text-blue-500 mt-1">Save backup to file</span>
          </button>
          <button
            type="button"
            class="flex flex-col items-center justify-center p-4 border border-yellow-100 bg-yellow-50/30 hover:bg-yellow-50 hover:border-yellow-300 rounded-2xl transition-all duration-200 group cursor-pointer"
            :disabled="isExporting || isImporting"
            @click="showImportConfirm = true"
          >
            <svg v-if="isImporting" class="w-8 h-8 text-yellow-600 animate-spin mb-2" fill="none" viewBox="0 0 24 24">
              <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"></circle>
              <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"></path>
            </svg>
            <svg v-else class="w-8 h-8 text-yellow-600 group-hover:scale-110 transition-transform mb-2" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-8l-4-4m0 0L8 8m4-4v12"/>
            </svg>
            <span class="font-semibold text-sm text-yellow-900">Import Data</span>
            <span class="text-[10px] text-yellow-600 mt-1">Restore data from file</span>
          </button>
        </div>
        <!-- Status Messages -->
        <div v-if="backupStatus.message" class="mt-4 p-3 rounded-xl text-center text-sm font-semibold transition-all duration-300"
             :class="backupStatus.type === 'success' ? 'bg-green-50 text-green-700 border border-green-200' : 'bg-red-50 text-red-700 border border-red-200'">
          {{ backupStatus.message }}
        </div>
      </section>
      <!-- Wi-Fi sync between devices -->
      <SyncSettings />
      <!-- App updates from GitHub Releases -->
      <AppUpdate />
      <!-- Shows (completed) -->
      <!-- Lists -->
      <section class="w-full p-4 bg-white border border-gray-200 rounded-3xl shadow-sm">
        <!-- Top section: title and arrow (opens all lists) -->
        <button
          @click="currentPage = 'lists'"
          class="w-full flex items-center justify-between text-left cursor-pointer group"
        >
          <h2 class="text-xl font-bold text-gray-800 group-hover:text-blue-600 transition-colors">
            Lists
          </h2>
          <svg class="w-5 h-5 text-gray-400 group-hover:text-blue-500 group-hover:translate-x-0.5 transition-all" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 5l7 7-7 7"/>
          </svg>
        </button>
        <!-- Actors tile first, then one tile per list (cover = first item's poster) -->
        <div class="mt-4 flex gap-3 overflow-x-auto scrollbar-hide pb-1">
          <button
            @click="openActors"
            class="relative flex-shrink-0 w-24 text-left cursor-pointer group"
          >
            <!-- Some reviewed actors have new titles -->
            <span
              v-if="actorsWithNew > 0"
              class="absolute top-1 left-1 z-10 h-6 px-1.5 flex items-center rounded-full bg-yellow-400 text-black text-xs font-bold shadow ring-2 ring-white animate-pulse"
              :title="`${actorsWithNew} ${actorsWithNew === 1 ? 'actor has' : 'actors have'} new titles`"
            >
              {{ actorsWithNew }} new
            </span>
            <img
              v-if="favoritePeople[0]?.profile_path"
              :src="`${TMDB_IMG}w185${favoritePeople[0].profile_path}`"
              alt="Actors"
              class="w-full aspect-[2/3] object-cover rounded-md bg-gray-200 group-hover:opacity-90 transition-opacity"
            />
            <div
              v-else
              class="w-full aspect-[2/3] rounded-md bg-gray-100 border border-dashed border-gray-300 flex flex-col items-center justify-center gap-1 text-gray-400 text-xs"
            >
              <svg class="w-8 h-8" fill="currentColor" viewBox="0 0 24 24">
                <path d="M12 12a5 5 0 100-10 5 5 0 000 10zm0 2c-4.42 0-8 2.24-8 5v1h16v-1c0-2.76-3.58-5-8-5z"/>
              </svg>
              Add actors
            </div>
            <p class="mt-1 text-sm font-semibold text-gray-800 truncate group-hover:text-blue-600">Actors</p>
            <p class="text-xs text-gray-500">{{ favoritePeople.length }} {{ favoritePeople.length === 1 ? 'actor' : 'actors' }}</p>
          </button>
          <button
            v-for="list in userLists"
            :key="list.list_id"
            @click="viewList(list)"
            class="flex-shrink-0 w-24 text-left cursor-pointer group"
          >
            <img
              v-if="listPreviewItems[list.list_id]?.[0]?.poster_path"
              :src="`${TMDB_IMG}w185${listPreviewItems[list.list_id][0].poster_path}`"
              :alt="list.name"
              class="w-full aspect-[2/3] object-cover rounded-md bg-gray-200 group-hover:opacity-90 transition-opacity"
            />
            <div
              v-else
              class="w-full aspect-[2/3] rounded-md bg-gray-100 border border-dashed border-gray-300 flex items-center justify-center text-gray-400 text-xs"
            >
              Empty
            </div>
            <p class="mt-1 text-sm font-semibold text-gray-800 truncate group-hover:text-blue-600">{{ list.name }}</p>
            <p class="text-xs text-gray-500">{{ list.item_count }} items</p>
          </button>
        </div>
      </section>
      <!-- Downloaded movies -->
      <section>
        <div class="flex items-center gap-2 mb-3">
          <span class="w-5 h-5 rounded-full bg-yellow-400 flex items-center justify-center">
            <svg class="w-3.5 h-3.5 text-white" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M12 4v12m0 0l-6-6m6 6l6-6M5 21h14"/>
            </svg>
          </span>
          <h2 class="text-xl font-bold flex-1">Downloaded</h2>
          <button @click="openCollection('downloaded')" class="flex items-center gap-1 text-sm font-semibold text-gray-500 hover:text-blue-600 transition-colors">
            All
            <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 5l7 7-7 7"/>
            </svg>
          </button>
        </div>
        <ScrollRow v-if="downloadedMovies.length > 0">
          <div
            v-for="media in downloadedMovies"
            :key="media.media_id"
            class="flex-shrink-0 w-24 cursor-pointer relative"
            @click="openMediaDetails(media)"
          >
            <img
              :src="media.poster_path ? `${TMDB_IMG}w185${media.poster_path}` : 'https://via.placeholder.com/200x300?text=No+Image'"
              :alt="media.title"
              class="w-full aspect-[2/3] object-cover rounded-md bg-gray-200"
            />
            <PosterActions :media-id="media.media_id" :release-date="media.release_date" :title="media.title" />
          </div>
        </ScrollRow>
        <p v-else class="text-sm text-gray-400">No downloaded movies yet.</p>
      </section>
      <section>
        <div class="flex items-center justify-between mb-3">
          <h2 class="text-xl font-bold">Shows</h2>
          <button @click="openCollection('shows')" class="flex items-center gap-1 text-sm font-semibold text-gray-500 hover:text-blue-600 transition-colors">
            All
            <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 5l7 7-7 7"/>
            </svg>
          </button>
        </div>
        <!-- Loading skeleton while next-episodes are being fetched -->
        <div v-if="isLoadingNextEpisodes" class="flex gap-2 overflow-x-auto scrollbar-hide pb-1">
          <div v-for="n in 4" :key="n" class="flex-shrink-0 w-24 aspect-[2/3] rounded-md bg-gray-200 animate-pulse"></div>
        </div>
        <!-- Shows list once loaded -->
        <template v-else>
          <ScrollRow v-if="profileAllShows.length > 0">
            <div
              v-for="[media, wl] in profileAllShows"
              :key="media.media_id"
              class="flex-shrink-0 w-24 cursor-pointer relative"
              @click="openMediaDetails(media, 'tv')"
            >
              <img
                :src="media.poster_path ? `${TMDB_IMG}w185${media.poster_path}` : 'https://via.placeholder.com/200x300?text=No+Image'"
                :alt="media.title"
                class="w-full aspect-[2/3] object-cover rounded-md bg-gray-200"
              />
              <!-- Status badge -->
              <span
                class="absolute top-1 right-1 text-[9px] font-bold px-1.5 py-0.5 rounded-full shadow"
                :class="{
                  'bg-gray-500 text-white': getShowStatus(media, wl) === 'not_started',
                  'bg-yellow-400 text-black': getShowStatus(media, wl) === 'watching',
                  'bg-green-500 text-white': getShowStatus(media, wl) === 'finished',
                }"
              >
                {{ getShowStatus(media, wl) === 'not_started' ? 'New' : getShowStatus(media, wl) === 'watching' ? 'Watching' : 'Done' }}
              </span>
            </div>
          </ScrollRow>
          <p v-else class="text-sm text-gray-400">No shows added yet. Search and add some!</p>
        </template>
      </section>
      <!-- Favorite shows -->
      <section>
        <div class="flex items-center gap-2 mb-3">
          <svg class="w-5 h-5 text-red-500" fill="currentColor" viewBox="0 0 24 24">
            <path d="M12 21.35l-1.45-1.32C5.4 15.36 2 12.28 2 8.5 2 5.42 4.42 3 7.5 3c1.74 0 3.41.81 4.5 2.09C13.09 3.81 14.76 3 16.5 3 19.58 3 22 5.42 22 8.5c0 3.78-3.4 6.86-8.55 11.54L12 21.35z"/>
          </svg>
          <h2 class="text-xl font-bold flex-1">Favorite shows</h2>
          <button @click="openCollection('favorite-shows')" class="flex items-center gap-1 text-sm font-semibold text-gray-500 hover:text-blue-600 transition-colors">
            All
            <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 5l7 7-7 7"/>
            </svg>
          </button>
        </div>
        <ScrollRow v-if="favoriteShows.length > 0">
          <div
            v-for="item in favoriteShows"
            :key="item.media_id"
            class="flex-shrink-0 w-24 cursor-pointer"
            @click="openMediaDetails({ id: item.media_id, media_type: 'tv', title: item.title, poster_path: item.poster_path }, 'tv')"
          >
            <img
              :src="item.poster_path ? `${TMDB_IMG}w185${item.poster_path}` : 'https://via.placeholder.com/200x300?text=No+Image'"
              :alt="item.title"
              class="w-full aspect-[2/3] object-cover rounded-md bg-gray-200"
            />
          </div>
        </ScrollRow>
        <div v-else class="flex gap-2 overflow-x-auto scrollbar-hide pb-1">
          <div v-for="n in 4" :key="n" class="flex-shrink-0 w-24 aspect-[2/3] rounded-md bg-gray-200"></div>
        </div>
      </section>
      <!-- Movies (watched) -->
      <section>
        <div class="flex items-center justify-between mb-3">
          <h2 class="text-xl font-bold">Movies</h2>
          <button @click="openCollection('movies')" class="flex items-center gap-1 text-sm font-semibold text-gray-500 hover:text-blue-600 transition-colors">
            All
            <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 5l7 7-7 7"/>
            </svg>
          </button>
        </div>
        <ScrollRow v-if="profileWatchedMovies.length > 0">
          <div
            v-for="[media] in profileWatchedMovies"
            :key="media.media_id"
            class="flex-shrink-0 w-24 cursor-pointer relative"
            @click="openMediaDetails(media)"
          >
            <img
              :src="media.poster_path ? `${TMDB_IMG}w185${media.poster_path}` : 'https://via.placeholder.com/200x300?text=No+Image'"
              :alt="media.title"
              class="w-full aspect-[2/3] object-cover rounded-md bg-gray-200"
            />
            <PosterActions :media-id="media.media_id" :release-date="media.release_date" :title="media.title" hide-watch />
            <FavoriteBadge v-if="favoriteMovieIds.has(media.media_id)" />
          </div>
        </ScrollRow>
        <div v-else class="flex gap-2 overflow-x-auto scrollbar-hide pb-1">
          <div v-for="n in 4" :key="n" class="flex-shrink-0 w-24 aspect-[2/3] rounded-md bg-gray-200"></div>
        </div>
      </section>
      <!-- Favorite movies -->
      <section>
        <div class="flex items-center gap-2 mb-3">
          <svg class="w-5 h-5 text-red-500" fill="currentColor" viewBox="0 0 24 24">
            <path d="M12 21.35l-1.45-1.32C5.4 15.36 2 12.28 2 8.5 2 5.42 4.42 3 7.5 3c1.74 0 3.41.81 4.5 2.09C13.09 3.81 14.76 3 16.5 3 19.58 3 22 5.42 22 8.5c0 3.78-3.4 6.86-8.55 11.54L12 21.35z"/>
          </svg>
          <h2 class="text-xl font-bold flex-1">Favorite movies</h2>
          <button @click="openCollection('favorite-movies')" class="flex items-center gap-1 text-sm font-semibold text-gray-500 hover:text-blue-600 transition-colors">
            All
            <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 5l7 7-7 7"/>
            </svg>
          </button>
        </div>
        <ScrollRow v-if="favoriteMovies.length > 0">
          <div
            v-for="item in favoriteMovies"
            :key="item.media_id"
            class="flex-shrink-0 w-24 cursor-pointer relative"
            @click="openMediaDetails({ id: item.media_id, media_type: 'movie', title: item.title, poster_path: item.poster_path }, 'movie')"
          >
            <img
              :src="item.poster_path ? `${TMDB_IMG}w185${item.poster_path}` : 'https://via.placeholder.com/200x300?text=No+Image'"
              :alt="item.title"
              class="w-full aspect-[2/3] object-cover rounded-md bg-gray-200"
            />
            <PosterActions :media-id="item.media_id" :release-date="item.release_date" :title="item.title" />
          </div>
        </ScrollRow>
        <div v-else class="flex gap-2 overflow-x-auto scrollbar-hide pb-1">
          <div v-for="n in 4" :key="n" class="flex-shrink-0 w-24 aspect-[2/3] rounded-md bg-gray-200"></div>
        </div>
      </section>
    </div>
  </div>
</template>
