<script setup lang="ts">
import { provideAppState } from './composables/useAppState';
import HomeView from './views/HomeView.vue';
import ShowsView from './views/ShowsView.vue';
import DiscoverView from './views/DiscoverView.vue';
import DetailsView from './views/DetailsView.vue';
import EpisodeView from './views/EpisodeView.vue';
import PersonView from './views/PersonView.vue';
import ProfileView from './views/ProfileView.vue';
import ListsView from './views/ListsView.vue';
import ListView from './views/ListView.vue';
import GenreView from './views/GenreView.vue';
import ActorsView from './views/ActorsView.vue';
import CollectionView from './views/CollectionView.vue';
import ListModals from './components/ListModals.vue';
import RemoveActorConfirm from './components/RemoveActorConfirm.vue';
import BottomNav from './components/BottomNav.vue';
import SelectionBar from './components/SelectionBar.vue';
import AppUpdate from './components/AppUpdate.vue';

const {
  currentPage,
  selectedMedia,
  selectedEpisode,
  selectedPerson,
  selectedList,
  selectedGenre,
  selectedCollection,
  route,
  showImportConfirm,
  showScrollToTop,
  scrollToTop,
  handleImportBackup,
} = provideAppState();
</script>
<template>
  <div class="min-h-screen bg-white text-black p-6 pb-24" style="padding-top: 0;">
    <router-view v-if="route.path === '/lists'" />
    <template v-else>
    <!-- <div class="flex items-center justify-between mb-8">
      <h1 class="text-3xl font-bold">Media Tracker</h1>
      <div class="flex items-center gap-4">
        <template v-if="tmdbSessionId && tmdbAccount">
          <div class="flex items-center gap-3 bg-gray-800 px-4 py-2 rounded-lg">
            <img
              v-if="tmdbAccount.avatar?.tmdb?.avatar_path"
              :src="`${TMDB_IMG}w45${tmdbAccount.avatar.tmdb.avatar_path}`"
              :alt="tmdbAccount.username"
              class="w-8 h-8 rounded-full"
            />
            <div>
              <p class="text-sm font-semibold">{{ tmdbAccount.name || tmdbAccount.username }}</p>
              <p class="text-xs text-gray-400">@{{ tmdbAccount.username }}</p>
            </div>
          </div>
        </template>
        <template v-else-if="tmdbSessionId">
          <span class="text-green-400 text-sm">✅ Connected to TMDB</span>
        </template>
        <template v-else>
          <button
            @click="startTmdbAuth"
            :disabled="isAuthenticating"
            class="bg-blue-600 hover:bg-blue-700 disabled:opacity-50 px-4 py-2 rounded-lg text-sm"
          >
            {{ isAuthenticating ? 'Authenticating...' : 'Connect to TMDB' }}
          </button>
          <template v-if="pendingRequestToken">
            <button
              @click="completeTmdbAuth"
              class="bg-green-600 hover:bg-green-700 px-4 py-2 rounded-lg text-sm"
            >
              I've Approved the App
            </button>
          </template>
        </template>
      </div>
    </div> -->
    <!-- KeepAlive to preserve page state and scroll -->
    <KeepAlive>
    <div :key="currentPage">
    <HomeView v-if="currentPage === 'home'" />
    <ShowsView v-else-if="currentPage === 'shows'" />
    <DiscoverView v-else-if="currentPage === 'discover'" />
    <DetailsView v-else-if="currentPage === 'details' && selectedMedia" />
    <EpisodeView v-else-if="currentPage === 'episode' && selectedMedia && selectedEpisode" />
    <PersonView v-else-if="currentPage === 'person' && selectedPerson" />
    <ProfileView v-else-if="currentPage === 'profile'" />
    <ListsView v-else-if="currentPage === 'lists'" />
    <ListView v-else-if="currentPage === 'list-view' && selectedList" />
    <GenreView v-else-if="currentPage === 'genre' && selectedGenre" />
    <ActorsView v-else-if="currentPage === 'actors'" />
    <CollectionView v-else-if="currentPage === 'collection' && selectedCollection" />
    </div>
    </KeepAlive>
    <ListModals />
    <RemoveActorConfirm />
    <SelectionBar />
    <BottomNav />
    </template>
    <AppUpdate mode="banner" />
    <!-- Import Backup Confirmation Modal -->
    <div v-if="showImportConfirm" class="fixed inset-0 bg-black/50 z-50 flex items-center justify-center p-4">
      <div class="bg-white rounded-lg p-6 max-w-sm w-full">
        <h3 class="text-lg font-bold mb-4 text-yellow-600">Import Database?</h3>
        <p class="text-gray-600 text-sm mb-6 leading-relaxed">
          Are you sure you want to import the database backup?
          <br/>
          <span class="text-red-500 font-bold">Warning:</span> This will replace and delete ALL current watchlist and favorites data! This action cannot be undone.
        </p>
        <div class="flex gap-3">
          <button
            @click="showImportConfirm = false"
            class="flex-1 bg-gray-200 hover:bg-gray-300 text-black font-semibold py-3 rounded-lg cursor-pointer text-sm"
          >
            Cancel
          </button>
          <button
            @click="handleImportBackup"
            class="flex-1 bg-yellow-500 hover:bg-yellow-600 text-black font-semibold py-3 rounded-lg cursor-pointer text-sm"
          >
            Yes, Import & Replace
          </button>
        </div>
      </div>
    </div>
    <!-- Floating Scroll to Top Button -->
    <button
      v-show="showScrollToTop"
      @click="scrollToTop"
      aria-label="Scroll to top"
      class="fixed bottom-24 right-6 z-[60] w-12 h-12 rounded-full bg-blue-400 hover:bg-black text-white shadow-lg hover:shadow-xl hover:scale-110 transition-all duration-200 flex items-center justify-center backdrop-blur-sm"
    >
      <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M5 15l7-7 7 7"/>
      </svg>
    </button>
  </div>
</template>
