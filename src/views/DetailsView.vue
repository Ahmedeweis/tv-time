<script setup lang="ts">
import { computed } from 'vue';
import { useAppState } from '../composables/useAppState';
import { useCopyFeedback } from '../composables/useCopyFeedback';
import PeopleRow from '../components/PeopleRow.vue';
import PosterActions from '../components/PosterActions.vue';

const {
  selectedMediaCast,
  logoUrl,
  currentPage,
  selectedMedia,
  showTrailerModal,
  trailerKey,
  tvSeasons,
  watchedEpisodes,
  similarMedia,
  similarScrollRef,
  activeDetailsTab,
  expandedSeason,
  seasonEpisodes,
  openAddToListModal,
  watchlistMediaIds,
  isWatched,
  getRandomCount,
  scrollLeft,
  scrollRight,
  goBack,
  openTrailer,
  openMediaDetails,
  toggleEpisode,
  openEpisodeDetails,
  toggleSeason,
  showUnwatchConfirm,
  seasonToUnwatch,
  handleSeasonCheckClick,
  confirmUnwatchSeason,
  showResetConfirm,
  resetDatabase,
  addToWatchlist,
  removeFromWatchlist,
  toggleWatchedStatus,
  getDaysUntilEpisode,
  toggleFavorite,
  isFavorite,
  toggleDownloaded,
  isDownloaded,
  isCurrentMediaInAnyList,
  getWatchlistEntry,
  TMDB_IMG,
} = useAppState();

// "Watched 19 Jul 2026" next to the check button (stored in UTC, shown in local time)
const watchedDateLabel = computed(() => {
  if (!selectedMedia.value || !isWatched(selectedMedia.value.id)) return null;
  const date = getWatchlistEntry(selectedMedia.value.id)?.[1].last_watched_date;
  if (!date) return null;
  return `Watched ${new Date(date).toLocaleDateString('en-GB', { day: 'numeric', month: 'short', year: 'numeric' })}`;
});

// Click the title to copy it
const { copiedKey: titleCopied, copy } = useCopyFeedback();
const copyTitle = () => copy(selectedMedia.value.title || selectedMedia.value.name);
</script>
<template>
  <div class="pb-24 -mx-6">
    <div class="relative">
      <img
        :src="selectedMedia.backdrop_path ? `${TMDB_IMG}w1280${selectedMedia.backdrop_path}` : (selectedMedia.poster_path ? `${TMDB_IMG}w780${selectedMedia.poster_path}` : 'https://via.placeholder.com/1280x720?text=No+Image')"
        :alt="selectedMedia.title || selectedMedia.name"
        class="w-full max-h-[35vh] aspect-video object-cover object-center"
      />
      <div class="absolute inset-0 bg-gradient-to-t from-black via-transparent to-transparent" />
      <button
        @click="goBack"
        class="absolute top-20 left-4 p-2 bg-black/30 rounded-full"
      >
        <svg class="w-6 h-6 text-white" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15 19l-7-7 7-7"/>
        </svg>
      </button>
      <!-- Heart Favorite Button -->
      <button
        @click.stop="toggleFavorite(selectedMedia.id, selectedMedia.media_type)"
        class="absolute top-20 right-4 flex items-center justify-center w-10 h-10 rounded-full"
        :class="isFavorite(selectedMedia.id) ? 'bg-red-500 text-white' : 'bg-black/30 text-white'"
      >
        <svg class="w-6 h-6" :fill="isFavorite(selectedMedia.id) ? 'currentColor' : 'none'" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 21.35l-1.45-1.32C5.4 15.36 2 12.28 2 8.5 2 5.42 4.42 3 7.5 3c1.74 0 3.41.81 4.5 2.09C13.09 3.81 14.76 3 16.5 3 19.58 3 22 5.42 22 8.5c0 3.78-3.4 6.86-8.55 11.54L12 21.35z"/>
        </svg>
      </button>
      <!-- Add to List Button -->
      <button
        @click.stop="openAddToListModal()"
        class="absolute top-20 right-16 flex items-center justify-center w-10 h-10 rounded-full transition-colors"
        :class="isCurrentMediaInAnyList ? 'bg-yellow-400 text-black shadow-lg' : 'bg-black/30 text-white'"
        :title="isCurrentMediaInAnyList ? 'Added to lists' : 'Add to list'"
      >
        <svg class="w-6 h-6" :fill="isCurrentMediaInAnyList ? 'currentColor' : 'none'" stroke="currentColor" viewBox="0 0 24 24">
          <rect x="3" y="4" width="18" height="18" rx="2" ry="2" stroke-width="2"/>
          <line x1="16" y1="2" x2="16" y2="6" stroke-width="2"/>
          <line x1="8" y1="2" x2="8" y2="6" stroke-width="2"/>
          <line x1="3" y1="10" x2="21" y2="10" stroke-width="2"/>
          <line x1="12" y1="14" x2="12" y2="18" stroke-width="2"/>
          <line x1="10" y1="16" x2="14" y2="16" stroke-width="2"/>
        </svg>
      </button>
      <!-- Lists Button -->
      <button
        @click.stop="currentPage = 'lists'"
        class="absolute top-20 right-28 flex items-center justify-center w-10 h-10 rounded-full bg-black/30 text-white"
      >
        <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <rect x="3" y="4" width="18" height="18" rx="2" ry="2" stroke-width="2"/>
          <line x1="16" y1="2" x2="16" y2="6" stroke-width="2"/>
          <line x1="8" y1="2" x2="8" y2="6" stroke-width="2"/>
          <line x1="3" y1="10" x2="21" y2="10" stroke-width="2"/>
        </svg>
      </button>
      <!-- Downloaded Button (movies only) -->
      <button
        v-if="selectedMedia.media_type === 'movie'"
        @click.stop="toggleDownloaded(selectedMedia.id)"
        class="absolute top-20 right-40 flex items-center justify-center w-10 h-10 rounded-full text-white transition-colors"
        :class="isDownloaded(selectedMedia.id, selectedMedia.media_type) ? 'bg-yellow-400 shadow-lg' : 'bg-black/30'"
        :title="isDownloaded(selectedMedia.id, selectedMedia.media_type) ? 'Downloaded' : 'Mark as downloaded'"
      >
        <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M12 4v12m0 0l-6-6m6 6l6-6M5 21h14"/>
        </svg>
      </button>
      <div class="absolute bottom-0 left-0 right-0 p-4 md:p-6 flex gap-4 items-end">
        <div class="flex-1">
          <h1
            class="text-xl md:text-3xl font-bold text-white mb-1 md:mb-2 cursor-pointer"
            title="Click to copy"
            @click="copyTitle"
          >
            {{ selectedMedia.title || selectedMedia.name }}
            <span v-if="titleCopied" class="ml-2 align-middle text-sm font-semibold text-yellow-400">Copied</span>
          </h1>
          <p class="text-white/90 text-sm md:text-lg mb-1 md:mb-2">
            <template v-if="selectedMedia.media_type === 'movie'">
              {{ selectedMedia.runtime ? `${Math.floor(selectedMedia.runtime / 60)}h ${selectedMedia.runtime % 60}m` : '2h 49m' }}
            </template>
            <template v-else>
              {{ (selectedMedia.number_of_seasons && selectedMedia.number_of_seasons > 0) ? (selectedMedia.number_of_seasons === 1 ? '1 Season' : `${selectedMedia.number_of_seasons} Seasons`) : '1 Season' }}
            </template>
            • {{ selectedMedia.genres?.map(g => g.name).join(', ') || 'Action, Adventure, Thriller' }}
          </p>
        </div>
      </div>
    </div>
    <div class="px-4 md:px-6 pt-4 md:pt-6 space-y-4 bg-[#F6F6F6]">
      <div class="flex flex-wrap items-center justify-between gap-2 md:gap-4 text-gray-500 text-sm md:text-base">
 <div class="flex flex-wrap items-center justify-start gap-3 md:gap-4">
         <div class="flex items-center gap-2">
          <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <rect x="3" y="4" width="18" height="18" rx="2" ry="2" stroke-width="2"/>
            <line x1="16" y1="2" x2="16" y2="6" stroke-width="2"/>
            <line x1="8" y1="2" x2="8" y2="6" stroke-width="2"/>
            <line x1="3" y1="10" x2="21" y2="10" stroke-width="2"/>
          </svg>
          <span>{{ selectedMedia.release_date || selectedMedia.first_air_date || 'May 17, 2025' }}</span>
        </div>
        <div class="flex items-center gap-2">
          <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15 12a3 3 0 11-6 0 3 3 0 016 0z"/>
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M2.458 12C3.732 7.943 7.523 5 12 5c4.478 0 8.268 2.943 9.542 7-1.274 4.057-5.064 7-9.542 7-4.477 0-8.268-2.943-9.542-7z"/>
          </svg>
          <span>{{ isWatched(selectedMedia.id) ? 'Watched' : 'Not watched' }}</span>
        </div>
 </div>
        <div v-if="watchlistMediaIds.has(selectedMedia.id)" class="flex items-center gap-2">
          <!-- Date it was marked watched -->
          <span v-if="watchedDateLabel" class="text-sm text-gray-500 whitespace-nowrap">{{ watchedDateLabel }}</span>
          <button
            @click="toggleWatchedStatus(selectedMedia.id)"
            :class="[
              'w-8 h-8 rounded-full flex items-center justify-center',
              isWatched(selectedMedia.id) ? 'bg-green-500' : 'bg-gray-300'
            ]"
          >
            <svg
              :class="[
                'w-5 h-5',
                isWatched(selectedMedia.id) ? 'text-white' : 'text-black'
              ]"
              fill="none"
              stroke="currentColor"
              viewBox="0 0 24 24"
            >
              <polyline points="20 6 9 17 4 12" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
            </svg>
          </button>
        </div>
      </div>
      <div class="flex border-b border-gray-200 w-full">
        <button
          @click="activeDetailsTab = 'about'"
          class="pb-2 px-6 text-center font-semibold w-1/2 transition-colors"
          :class="activeDetailsTab === 'about' ? 'border-b-2 border-black' : 'text-gray-500'"
        >
          ABOUT
        </button>
        <button
          v-if="selectedMedia.media_type === 'tv' || selectedMedia.name"
          @click="activeDetailsTab = 'episodes'"
          class="pb-2 px-6 text-center font-semibold w-1/2 transition-colors"
          :class="activeDetailsTab === 'episodes' ? 'border-b-2 border-black' : 'text-gray-500'"
        >
          EPISODES
        </button>
        <button
          v-else
          @click="activeDetailsTab = 'more'"
          class="pb-2 px-6 text-center font-semibold w-1/2 transition-colors"
          :class="activeDetailsTab === 'more' ? 'border-b-2 border-black' : 'text-gray-500'"
        >
          MORE
        </button>
      </div>
      <div v-if="activeDetailsTab === 'about'" class="space-y-4">
        <div class="flex justify-between items-center ">
          <p class="text-gray-600">Where to watch</p>
        </div>
        <p class="text-gray-500 pb-4 border-b border-gray-200">Not available</p>
        <div>
          <p class="text-gray-600 mb-2">Movie info</p>
          <div class="flex items-center gap-2 mb-2">
            <img :src="logoUrl" alt="App icon" class="w-5 h-5">
            <div class="flex items-center gap-0.5">
              <svg class="w-4 h-4 text-yellow-500" fill="currentColor" viewBox="0 0 24 24">
                <polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/>
              </svg>
              <svg class="w-4 h-4 text-yellow-500" fill="currentColor" viewBox="0 0 24 24">
                <polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/>
              </svg>
              <svg class="w-4 h-4 text-yellow-500" fill="currentColor" viewBox="0 0 24 24">
                <polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/>
              </svg>
              <svg class="w-4 h-4 text-yellow-500" fill="currentColor" viewBox="0 0 24 24">
                <polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/>
              </svg>
              <svg class="w-4 h-4 text-yellow-500" fill="currentColor" viewBox="0 0 24 24">
                <polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/>
              </svg>
            </div>
            <span class="font-semibold">{{ (selectedMedia.vote_average / 2)?.toFixed(1) || '4.3' }}/5</span>
            <span class="text-gray-500">{{ selectedMedia.vote_count?.toLocaleString() || '9.4K' }} ratings</span>
          </div>
          <p class="text-gray-700 mb-4 border-b border-gray-200 pb-2">
            {{ selectedMedia.overview || 'Ethan Hunt and the IMF team race against time to find the Entity, a rogue artificial intelligence that can destroy mankind.' }}
          </p>
          <div
            @click="openTrailer"
            class="flex items-center gap-4 rounded-lg p-0 md:p-4 mb-4 border-b border-gray-200 pb-2 cursor-pointer transition-colors"
          >
            <div class="relative">
              <img
                :src="selectedMedia.backdrop_path ? `${TMDB_IMG}w300${selectedMedia.backdrop_path}` : (selectedMedia.poster_path ? `${TMDB_IMG}w300${selectedMedia.poster_path}` : 'https://via.placeholder.com/300x170?text=No+Image')"
                :alt="selectedMedia.title || selectedMedia.name"
                class="w-32 aspect-[16/9] object-cover rounded"
              />
              <div class="absolute inset-0 flex items-center justify-center">
                <div class="bg-black/60 rounded-full p-3">
                  <svg class="w-6 h-6 text-white" fill="currentColor" viewBox="0 0 24 24">
                    <polygon points="5 3 19 12 5 21 5 3"/>
                  </svg>
                </div>
              </div>
            </div>
            <div>
              <p class="font-semibold">Watch trailer</p>
              <p class="text-gray-500 text-lg">02:01</p>
            </div>
          </div>
          <!-- Trailer Modal -->
          <div v-if="showTrailerModal" class="fixed inset-0  bg-black/80 z-50 flex items-center justify-center p-4">
            <div class="relative w-full max-w-4xl aspect-video">
              <button
                @click="showTrailerModal = false"
                class="absolute -top-12 right-0 text-white text-3xl hover:text-gray-300"
              >
                &times;
              </button>
              <iframe
                :src="`https://www.youtube.com/embed/${trailerKey}?autoplay=1`"
                :title="`${selectedMedia.title || selectedMedia.name} Trailer`"
                class="w-full h-full rounded-lg"
                frameborder="0"
                allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture"
                allowfullscreen
              ></iframe>
            </div>
          </div>
        </div>
        <div class="flex items-center gap-2 text-gray-500 mb-4 border-b border-gray-200 pb-2">
          <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path d="M17 21v-2a4 4 0 00-4-4H5a4 4 0 00-4 4v2"/>
            <circle cx="9" cy="7" r="4"/>
            <path d="M23 21v-2a4 4 0 00-3-3.87"/>
            <path d="M16 3.13a4 4 0 010 7.75"/>
          </svg>
          <span>{{ getRandomCount() }} added this movie</span>
        </div>
        <div v-if="selectedMediaCast.length > 0" class="mb-4 border-b border-gray-200 pb-4">
          <p class="font-semibold mb-3 text-lg">Cast</p>
          <PeopleRow :people="selectedMediaCast" />
        </div>
        <div class="mb-4">
          <p class="font-semibold mb-3 text-lg">Similar</p>
          <div class="relative">
            <button
              @click="scrollLeft"
              class="hidden md:block absolute left-0 top-1/2 -translate-y-1/2 z-10 bg-white/80 hover:bg-white rounded-full p-1 shadow-md"
            >
              <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15 19l-7-7 7-7" />
              </svg>
            </button>
            <div
              ref="similarScrollRef"
              class="flex gap-3 overflow-x-auto pb-2 scrollbar-hide"
            >
              <div
                v-for="media in similarMedia"
                :key="media.id"
                class="cursor-pointer hover:opacity-80 flex-shrink-0 w-2/5 sm:w-1/4 md:w-1/6 relative"
              >
                <img
                  :src="media.backdrop_path ? `${TMDB_IMG}w300${media.backdrop_path}` : (media.poster_path ? `${TMDB_IMG}w300${media.poster_path}` : 'https://via.placeholder.com/300x170?text=No+Image')"
                  :alt="media.title || media.name"
                  class="w-full aspect-[16/9] object-cover rounded-lg"
                  @click="openMediaDetails(media, media.media_type)"
                />
                <!-- Download sits below the add-to-watchlist button in this row -->
                <PosterActions :media-id="media.id" :release-date="media.release_date" :media-type="media.media_type" :title="media.title || media.name" below />
                <button
                  @click.stop="addToWatchlist(media.id, media.media_type)"
                  class="absolute top-2 right-2 w-6 h-6 flex items-center justify-center rounded transition-colors"
                  :class="watchlistMediaIds.has(media.id) ? 'bg-yellow-400' : 'border-2 border-yellow-400'"
                >
                  <svg
                    v-if="watchlistMediaIds.has(media.id)"
                    class="w-4 h-4 text-black"
                    fill="none"
                    stroke="currentColor"
                    viewBox="0 0 24 24"
                  >
                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M5 13l4 4L19 7" />
                  </svg>
                  <svg
                    v-else
                    class="w-4 h-4 text-yellow-400"
                    fill="none"
                    stroke="currentColor"
                    viewBox="0 0 24 24"
                  >
                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M12 4v16m8-8H4" />
                  </svg>
                </button>
                <p class="text-sm font-medium mt-1 truncate">{{ media.title || media.name }}</p>
              </div>
            </div>
            <button
              @click="scrollRight"
              class="hidden md:block absolute right-0 top-1/2 -translate-y-1/2 z-10 bg-white/80 hover:bg-white rounded-full p-1 shadow-md"
            >
              <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 5l7 7-7 7" />
              </svg>
            </button>
          </div>
          <p v-if="similarMedia.length === 0" class="text-gray-500">No similar media found.</p>
        </div>
      </div>
      <div v-else-if="activeDetailsTab === 'more'" class="space-y-4">
        <div class="grid grid-cols-2 gap-4">
          <div class="bg-gray-50 p-3 rounded-lg">
            <p class="text-gray-500 text-sm">Status</p>
            <p class="font-semibold">{{ selectedMedia.status || 'Released' }}</p>
          </div>
          <div class="bg-gray-50 p-3 rounded-lg">
            <p class="text-gray-500 text-sm">Release Date</p>
            <p class="font-semibold">{{ selectedMedia.release_date || selectedMedia.first_air_date || 'N/A' }}</p>
          </div>
          <div class="bg-gray-50 p-3 rounded-lg">
            <p class="text-gray-500 text-sm">Language</p>
            <p class="font-semibold">{{ selectedMedia.original_language?.toUpperCase() || 'English' }}</p>
          </div>
          <div class="bg-gray-50 p-3 rounded-lg">
            <p class="text-gray-500 text-sm">Popularity</p>
            <p class="font-semibold">{{ selectedMedia.popularity?.toFixed(1) || '0' }}</p>
          </div>
          <div class="bg-gray-50 p-3 rounded-lg col-span-2">
            <p class="text-gray-500 text-sm">Genres</p>
            <div class="flex flex-wrap gap-2 mt-1">
              <span v-for="genre in (selectedMedia.genres || [])" :key="genre.id" class="bg-yellow-100 text-yellow-800 px-3 py-1 rounded-full text-sm">
                {{ genre.name }}
              </span>
            </div>
          </div>
          <div v-if="selectedMedia.runtime" class="bg-gray-50 p-3 rounded-lg">
            <p class="text-gray-500 text-sm">Runtime</p>
            <p class="font-semibold">{{ Math.floor(selectedMedia.runtime / 60) }}h {{ selectedMedia.runtime % 60 }}m</p>
          </div>
          <div v-if="selectedMedia.number_of_seasons" class="bg-gray-50 p-3 rounded-lg">
            <p class="text-gray-500 text-sm">Seasons</p>
            <p class="font-semibold">{{ selectedMedia.number_of_seasons }}</p>
          </div>
          <div v-if="selectedMedia.number_of_episodes" class="bg-gray-50 p-3 rounded-lg">
            <p class="text-gray-500 text-sm">Episodes</p>
            <p class="font-semibold">{{ selectedMedia.number_of_episodes }}</p>
          </div>
        </div>
        <div v-if="selectedMedia.tagline" class="border-t border-gray-200 pt-4">
          <p class="text-gray-500 text-sm mb-2">Tagline</p>
          <p class="italic text-gray-700">"{{ selectedMedia.tagline }}"</p>
        </div>
      </div>
      <div v-else-if="activeDetailsTab === 'episodes'" class="space-y-4 p-0 md:p-4 rounded-lg" style="background-color: #F6F6F6;">
        <div v-if="tvSeasons.length === 0" class="text-gray-500 text-center py-4">No seasons found.</div>
        <div v-else class="space-y-2">
          <div v-for="season in tvSeasons" :key="season.id" class="border border-gray-200 rounded-lg overflow-hidden">
            <button
              @click="toggleSeason(season.season_number, selectedMedia.id)"
              class="w-full flex justify-between items-center p-3 md:p-4 bg-white hover:bg-gray-100 transition-colors"
            >
              <div class="flex items-center gap-3">
                <span class="font-semibold text-base md:text-lg text-left">{{ season.name }}</span>
                <svg :class="['w-5 h-5 transition-transform', expandedSeason === season.season_number ? 'rotate-180' : '']" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 9l-7 7-7-7"/>
                </svg>
              </div>
              <div class="flex items-center gap-3">
                <span class="text-gray-500 text-sm">{{ Array.from(watchedEpisodes).filter(k => k.startsWith(season.season_number + '-')).length }}/{{ season.episode_count }}</span>
                <button
                  @click.stop="handleSeasonCheckClick(selectedMedia.id, season.season_number)"
                  :class="['w-8 h-8 rounded-full flex items-center justify-center border-2 shrink-0', Array.from(watchedEpisodes).filter(k => k.startsWith(season.season_number + '-')).length === season.episode_count ? 'bg-green-500 border-green-500 text-white' : 'border-gray-300 text-gray-300 hover:border-gray-400']"
                  title="Mark all episodes as watched"
                >
                  <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <polyline points="20 6 9 17 4 12" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
                  </svg>
                </button>
              </div>
            </button>
            <div v-if="expandedSeason === season.season_number" class="bg-white p-2 border-t border-gray-200">
              <div v-if="seasonEpisodes.length === 0" class="text-center text-gray-400 py-4">Loading episodes...</div>
              <div v-else class="space-y-2">
                <div
                  v-for="ep in seasonEpisodes"
                  :key="ep.id"
                  :class="['flex items-center gap-3 p-2 rounded-lg cursor-pointer', getDaysUntilEpisode(ep.air_date) !== null && getDaysUntilEpisode(ep.air_date) > 0 ? 'bg-yellow-50' : 'hover:bg-gray-50']"
                  @click="openEpisodeDetails(season.season_number, ep)"
                >
                  <img
                    :src="ep.still_path ? `${TMDB_IMG}w185${ep.still_path}` : 'https://via.placeholder.com/185x104?text=No+Image'"
                    :alt="ep.name"
                    class="w-24 aspect-video object-cover rounded"
                  />
                  <div class="flex-1 min-w-0">
                    <p class="font-semibold text-sm text-gray-700">S{{ season.season_number.toString().padStart(2, '0') }} | E{{ ep.episode_number.toString().padStart(2, '0') }}</p>
                    <p class="text-sm text-gray-500 line-clamp-1">{{ ep.name }}</p>
                  </div>
                  <div v-if="getDaysUntilEpisode(ep.air_date) !== null && getDaysUntilEpisode(ep.air_date) > 0" class="text-lg font-bold text-black">
                    {{ getDaysUntilEpisode(ep.air_date) }} Day
                  </div>
                  <button
                    v-else
                    @click.stop="toggleEpisode(selectedMedia.id, season.season_number, ep.episode_number)"
                    :class="['w-8 h-8 rounded-full flex items-center justify-center border-2 shrink-0', watchedEpisodes.has(season.season_number + '-' + ep.episode_number) ? 'bg-green-500 border-green-500 text-white' : 'border-gray-300 text-gray-300 hover:border-gray-400']"
                  >
                    <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                      <polyline points="20 6 9 17 4 12" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
                    </svg>
                  </button>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>
      <!-- Unwatch Season Confirmation Modal -->
      <div v-if="showUnwatchConfirm" class="fixed inset-0 bg-black/50 z-50 flex items-center justify-center p-4">
        <div class="bg-white rounded-lg p-6 max-w-sm w-full">
          <h3 class="text-lg font-bold mb-4">Unwatch Season?</h3>
          <p class="text-gray-600 mb-6">Are you sure you want to mark all episodes in this season as not watched?</p>
          <div class="flex gap-3">
            <button
              @click="showUnwatchConfirm = false; seasonToUnwatch = null"
              class="flex-1 bg-gray-200 hover:bg-gray-300 text-black font-semibold py-3 rounded-lg"
            >
              Cancel
            </button>
            <button
              @click="confirmUnwatchSeason"
              class="flex-1 bg-red-500 hover:bg-red-600 text-white font-semibold py-3 rounded-lg"
            >
              Yes, Unwatch
            </button>
          </div>
        </div>
      </div>
      <!-- Reset Database Confirmation Modal -->
      <div v-if="showResetConfirm" class="fixed inset-0 bg-black/50 z-50 flex items-center justify-center p-4">
        <div class="bg-white rounded-lg p-6 max-w-sm w-full">
          <h3 class="text-lg font-bold mb-4 text-red-600">Reset Entire Database?</h3>
          <p class="text-gray-600 mb-6">Are you sure you want to delete ALL your data? This cannot be undone!</p>
          <div class="flex gap-3">
            <button
              @click="showResetConfirm = false"
              class="flex-1 bg-gray-200 hover:bg-gray-300 text-black font-semibold py-3 rounded-lg"
            >
              Cancel
            </button>
            <button
              @click="resetDatabase"
              class="flex-1 bg-red-600 hover:bg-red-700 text-white font-semibold py-3 rounded-lg"
            >
              Yes, Reset Everything
            </button>
          </div>
        </div>
      </div>
    </div>
    <button
      v-if="!watchlistMediaIds.has(selectedMedia.id)"
      @click="addToWatchlist(selectedMedia.id, selectedMedia.media_type)"
      class="fixed bottom-20 left-0 right-0 mx-4 md:mx-6 bg-yellow-400 hover:bg-yellow-500 text-black font-bold text-base md:text-xl py-3 md:py-4 rounded-t-xl flex items-center justify-center gap-2"
    >
      <svg class="w-7 h-7" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <line x1="12" y1="5" x2="12" y2="19" stroke-width="2"/>
        <line x1="5" y1="12" x2="19" y2="12" stroke-width="2"/>
      </svg>
      {{ selectedMedia.media_type === 'tv' ? 'ADD SHOW' : 'ADD MOVIE' }}
    </button>
    <button
      v-else
      @click="removeFromWatchlist(selectedMedia.id, selectedMedia.media_type)"
      class="fixed bottom-20 left-0 right-0 mx-4 md:mx-6 bg-red-500 hover:bg-red-600 text-white font-bold text-base md:text-xl py-3 md:py-4 rounded-t-xl flex items-center justify-center gap-2"
    >
      <svg class="w-7 h-7" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <line x1="18" y1="6" x2="6" y2="18" stroke-width="2"/>
        <line x1="6" y1="6" x2="18" y2="18" stroke-width="2"/>
      </svg>
      {{ selectedMedia.media_type === 'tv' ? 'REMOVE SHOW' : 'REMOVE MOVIE' }}
    </button>
  </div>
</template>
