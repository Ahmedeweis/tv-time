<script setup lang="ts">
import { useAppState } from '../composables/useAppState';
import PosterActions from '../components/PosterActions.vue';

const {
  currentPage,
  searchQuery,
  searchResults,
  searchFilter,
  searchResultsMovies,
  searchResultsTv,
  setSearchFilter,
  loading,
  discoverPageContainerRef,
  watchlistMediaIds,
  getReleaseYear,
  openMediaDetails,
  search,
  addToWatchlist,
  moviesIcon,
  TMDB_IMG,
} = useAppState();
</script>
<template>
  <div
    ref="discoverPageContainerRef"
    class="h-screen overflow-y-auto pb-24"
  >
    <!-- Sticky Top Search Container -->
    <div class="sticky top-0 z-40 bg-[#F6F6F6]/95 backdrop-blur-md px-3 md:px-6 pb-4 pt-5 border-b border-gray-200/50">
      <div class="flex gap-2 md:gap-4 items-center">
        <div class="flex-1 min-w-0 relative">
          <!-- Search Icon on Left -->
          <svg class="absolute left-3 top-1/2 -translate-y-1/2 w-5 h-5 text-gray-500" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <circle cx="11" cy="11" r="8" stroke-width="2"/>
            <line x1="21" y1="21" x2="16.65" y2="16.65" stroke-width="2"/>
          </svg>
          <input
            v-model="searchQuery"
            type="text"
            placeholder="Search movies or TV shows..."
            class="w-full bg-white text-black border border-gray-300 rounded-lg pl-10 pr-10 py-2 focus:outline-none focus:ring-2 focus:ring-blue-500"
            @keyup.enter="search"
          />
          <!-- Clear (X) Icon on Right -->
          <button
            v-if="searchQuery"
            @click="searchQuery = ''"
            class="absolute right-3 top-1/2 -translate-y-1/2 w-5 h-5 text-gray-500 hover:text-gray-700"
          >
            <svg fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <line x1="18" y1="6" x2="6" y2="18" stroke-width="2"/>
              <line x1="6" y1="6" x2="18" y2="18" stroke-width="2"/>
            </svg>
          </button>
        </div>
        <button
          @click="search"
          :disabled="loading"
          class="bg-blue-600 hover:bg-blue-700 disabled:opacity-50 px-3 md:px-6 py-2 rounded-lg text-white text-sm md:text-base flex-shrink-0"
        >
          {{ loading ? 'Searching...' : 'Search' }}
        </button>
        <!-- Cancel Button to go back home -->
        <button
          @click="currentPage = 'home'; searchQuery = ''"
          class="text-gray-700 hover:text-gray-900 font-medium text-sm md:text-base flex-shrink-0"
        >
          Cancel
        </button>
      </div>
      <!-- Sticky Filter Tabs -->
      <div v-if="searchResults.length > 0" class="mt-5 flex items-center gap-2 flex-wrap">
        <button
          @click="setSearchFilter('all')"
          class="inline-flex items-center gap-1.5 px-4 py-1.5 rounded-full text-sm font-semibold transition-all duration-200"
          :class="searchFilter === 'all' ? 'bg-gray-900 text-white shadow hover:bg-black' : 'bg-gray-100 text-gray-700 hover:bg-gray-200'"
        >
          <span>All</span>
          <span class="text-xs px-1.5 py-0.5 rounded-full" :class="searchFilter === 'all' ? 'bg-white/20 text-white' : 'bg-gray-200 text-gray-600'">{{ searchResults.length }}</span>
        </button>
        <button
          @click="setSearchFilter('movie')"
          class="inline-flex items-center gap-1.5 px-4 py-1.5 rounded-full text-sm font-semibold transition-all duration-200"
          :class="searchFilter === 'movie' ? 'bg-red-600 text-white shadow hover:bg-red-700' : 'bg-gray-100 text-gray-700 hover:bg-gray-200'"
        >
          <span>Movies</span>
          <span class="text-xs px-1.5 py-0.5 rounded-full" :class="searchFilter === 'movie' ? 'bg-white/20 text-white' : 'bg-gray-200 text-gray-600'">{{ searchResultsMovies.length }}</span>
        </button>
        <button
          @click="setSearchFilter('tv')"
          class="inline-flex items-center gap-1.5 px-4 py-1.5 rounded-full text-sm font-semibold transition-all duration-200"
          :class="searchFilter === 'tv' ? 'bg-green-600 text-white shadow hover:bg-green-700' : 'bg-gray-100 text-gray-700 hover:bg-gray-200'"
        >
          <span>TV Shows</span>
          <span class="text-xs px-1.5 py-0.5 rounded-full" :class="searchFilter === 'tv' ? 'bg-white/20 text-white' : 'bg-gray-200 text-gray-600'">{{ searchResultsTv.length }}</span>
        </button>
      </div>
    </div>
    <!-- Search Results -->
    <div v-if="searchResults.length > 0" class="px-1 md:px-6 mt-4">
      <div class="space-y-3">
        <template v-if="searchFilter === 'all'">
          <section v-if="searchResultsMovies.length > 0" class="mb-10">
            <h3 class="text-lg font-bold text-red-600 mb-4 border-b-2 border-gray-200 pb-2 flex items-center gap-2">
              <span>Movies</span>
              <span class="text-xs bg-red-50 text-red-600 px-2 py-0.5 rounded-full border border-red-100">{{ searchResultsMovies.length }}</span>
            </h3>
            <div class="space-y-3">
              <div
                v-for="item in searchResultsMovies"
                :key="item.id"
                class="flex items-center gap-3 md:gap-4 cursor-pointer hover:bg-gray-50 p-2 md:p-4"
                @click="openMediaDetails(item)"
              >
                <div class="relative w-16 flex-shrink-0">
                  <img
                    :src="item.poster_path ? `${TMDB_IMG}w92${item.poster_path}` : 'https://via.placeholder.com/100x150?text=No+Image'"
                    :alt="item.title || item.name"
                    class="w-full aspect-[2/3] object-cover rounded"
                    @error="console.log('Image load error:', item.poster_path, $event)"
                  />
                  <PosterActions :media-id="item.id" :release-date="item.release_date" :title="item.title || item.name" />
                </div>
                <div class="flex-1 min-w-0 md:pl-4">
                  <div class="flex items-center gap-2">
                    <h3 class="font-semibold text-base md:text-lg leading-tight">{{ item.title || item.name }}<span v-if="getReleaseYear(item)" class="text-gray-500 font-medium"> ({{ getReleaseYear(item) }})</span></h3>
                  </div>
                  <div class="flex flex-wrap items-center gap-x-2 gap-y-0.5 mt-1">
                    <img :src="moviesIcon" alt="Movie icon" class="w-4 h-4 md:w-5 md:h-5" />
                    <p class="text-xs md:text-sm text-black">{{ item.randomCount }} added this movie</p>
                    <p
                      class="text-sm md:text-xl font-bold text-red-600"
                    >
                      Movie
                    </p>
                  </div>
                </div>
                <button
                  v-if="!watchlistMediaIds.has(item.id)"
                  @click.stop="addToWatchlist(item.id, item.media_type || (item.title ? 'movie' : 'tv'))"
                  class="w-10 h-10 md:w-12 md:h-12 flex-shrink-0 flex items-center justify-center bg-white border-2 border-gray-400 rounded-lg hover:bg-gray-100"
                >
                  <svg class="w-6 h-6 text-gray-700" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <line x1="12" y1="5" x2="12" y2="19" stroke-width="2"/>
                    <line x1="5" y1="12" x2="19" y2="12" stroke-width="2"/>
                  </svg>
                </button>
                <div
                  v-else
                  class="w-10 h-10 md:w-12 md:h-12 flex-shrink-0 flex items-center justify-center bg-yellow-400 rounded-lg text-black"
                  title="Already in watchlist"
                >
                  <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <polyline points="20 6 9 17 4 12" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"></polyline>
                  </svg>
                </div>
              </div>
            </div>
          </section>
          <section v-if="searchResultsTv.length > 0">
            <h3 class="text-lg font-bold text-green-600 mb-4 border-b-2 border-gray-200 pb-2 flex items-center gap-2">
              <span>TV Shows</span>
              <span class="text-xs bg-green-50 text-green-600 px-2 py-0.5 rounded-full border border-green-100">{{ searchResultsTv.length }}</span>
            </h3>
            <div class="space-y-3">
              <div
                v-for="item in searchResultsTv"
                :key="item.id"
                class="flex items-center gap-3 md:gap-4 cursor-pointer hover:bg-gray-50 p-2 md:p-4"
                @click="openMediaDetails(item)"
              >
                <img
                  :src="item.poster_path ? `${TMDB_IMG}w92${item.poster_path}` : 'https://via.placeholder.com/100x150?text=No+Image'"
                  :alt="item.title || item.name"
                  class="w-16 flex-shrink-0 aspect-[2/3] object-cover rounded"
                  @error="console.log('Image load error:', item.poster_path, $event)"
                />
                <div class="flex-1 min-w-0 md:pl-4">
                  <div class="flex items-center gap-2">
                    <h3 class="font-semibold text-base md:text-lg leading-tight">{{ item.title || item.name }}<span v-if="getReleaseYear(item)" class="text-gray-500 font-medium"> ({{ getReleaseYear(item) }})</span></h3>
                  </div>
                  <div class="flex flex-wrap items-center gap-x-2 gap-y-0.5 mt-1">
                    <img :src="moviesIcon" alt="Movie icon" class="w-4 h-4 md:w-5 md:h-5" />
                    <p class="text-xs md:text-sm text-black">{{ item.randomCount }} added this show</p>
                    <p
                      class="text-sm md:text-xl font-bold text-green-600"
                    >
                      TV Show
                    </p>
                  </div>
                </div>
                <button
                  v-if="!watchlistMediaIds.has(item.id)"
                  @click.stop="addToWatchlist(item.id, item.media_type || (item.title ? 'movie' : 'tv'))"
                  class="w-10 h-10 md:w-12 md:h-12 flex-shrink-0 flex items-center justify-center bg-white border-2 border-gray-400 rounded-lg hover:bg-gray-100"
                >
                  <svg class="w-6 h-6 text-gray-700" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <line x1="12" y1="5" x2="12" y2="19" stroke-width="2"/>
                    <line x1="5" y1="12" x2="19" y2="12" stroke-width="2"/>
                  </svg>
                </button>
                <div
                  v-else
                  class="w-10 h-10 md:w-12 md:h-12 flex-shrink-0 flex items-center justify-center bg-yellow-400 rounded-lg text-black"
                  title="Already in watchlist"
                >
                  <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <polyline points="20 6 9 17 4 12" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"></polyline>
                  </svg>
                </div>
              </div>
            </div>
          </section>
        </template>
        <template v-else>
          <div
            v-for="item in (searchFilter === 'movie' ? searchResultsMovies : searchResultsTv)"
            :key="item.id"
            class="flex items-center gap-3 md:gap-4 cursor-pointer hover:bg-gray-50 p-2 md:p-4"
            @click="openMediaDetails(item)"
          >
            <div class="relative w-16 flex-shrink-0">
              <img
                :src="item.poster_path ? `${TMDB_IMG}w92${item.poster_path}` : 'https://via.placeholder.com/100x150?text=No+Image'"
                :alt="item.title || item.name"
                class="w-full aspect-[2/3] object-cover rounded"
                @error="console.log('Image load error:', item.poster_path, $event)"
              />
              <PosterActions :media-id="item.id" :release-date="item.release_date" :media-type="searchFilter" :title="item.title || item.name" />
            </div>
            <div class="flex-1 min-w-0 md:pl-4">
              <div class="flex items-center gap-2">
                <h3 class="font-semibold text-base md:text-lg leading-tight">{{ item.title || item.name }}<span v-if="getReleaseYear(item)" class="text-gray-500 font-medium"> ({{ getReleaseYear(item) }})</span></h3>
              </div>
              <div class="flex flex-wrap items-center gap-x-2 gap-y-0.5 mt-1">
                <img :src="moviesIcon" alt="Movie icon" class="w-4 h-4 md:w-5 md:h-5" />
                <p class="text-xs md:text-sm text-black">{{ item.randomCount }} added this {{ searchFilter === 'movie' ? 'movie' : 'show' }}</p>
                <p
                  class="text-sm md:text-xl font-bold"
                  :class="searchFilter === 'movie' ? 'text-red-600' : 'text-green-600'"
                >
                  {{ searchFilter === 'movie' ? 'Movie' : 'TV Show' }}
                </p>
              </div>
            </div>
            <button
              v-if="!watchlistMediaIds.has(item.id)"
              @click.stop="addToWatchlist(item.id, item.media_type || (item.title ? 'movie' : 'tv'))"
              class="w-10 h-10 md:w-12 md:h-12 flex-shrink-0 flex items-center justify-center bg-white border-2 border-gray-400 rounded-lg hover:bg-gray-100"
            >
              <svg class="w-6 h-6 text-gray-700" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <line x1="12" y1="5" x2="12" y2="19" stroke-width="2"/>
                <line x1="5" y1="12" x2="19" y2="12" stroke-width="2"/>
              </svg>
            </button>
            <div
              v-else
              class="w-10 h-10 md:w-12 md:h-12 flex-shrink-0 flex items-center justify-center bg-yellow-400 rounded-lg text-black"
              title="Already in watchlist"
            >
              <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <polyline points="20 6 9 17 4 12" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"></polyline>
              </svg>
            </div>
          </div>
        </template>
      </div>
    </div>
  </div>
</template>
