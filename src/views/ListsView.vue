<script setup lang="ts">
import { useAppState } from '../composables/useAppState';
import PosterActions from '../components/PosterActions.vue';
import { ref, onMounted } from 'vue';
import { genreAr } from '../genreNames';
import { useFavoritePeople } from '../composables/useFavoritePeople';

const {
  listsPageContainerRef,
  userLists,
  listPreviewItems,
  showCreateListModal,
  showDeleteListConfirm,
  listToDelete,
  navigateToPage,
  openRenameList,
  viewList,
  openGenre,
  openFavoritePeople,
  openPersonDetails,
  invoke,
  TMDB_IMG,
} = useAppState();

// Favorite actors card (opens ActorsView; a photo opens that actor directly)
const {
  people: favoritePeople,
  load: loadFavoritePeople,
  reset: resetActorsSearch,
  totalWithNew: actorsWithNew,
  newCounts: actorNewCounts,
  checkUpdates: checkActorUpdates,
} = useFavoritePeople();
const openActors = () => {
  resetActorsSearch();
  openFavoritePeople();
};

// Automatic genre "lists" built from the library (not stored, separate from the user's own lists)
interface GenreSummary {
  name: string;
  count: number;
  movies: number;
  shows: number;
  preview: { media_id: number; title: string; poster_path: string | null }[];
}
const genres = ref<GenreSummary[]>([]);
onMounted(async () => {
  loadFavoritePeople().then(checkActorUpdates);
  try {
    genres.value = (await invoke('get_library_genres')) as GenreSummary[];
  } catch (e) {
    console.error('Load genres failed:', e);
  }
});
</script>
<template>
  <div
    ref="listsPageContainerRef"
    class="-mx-6 h-screen overflow-y-auto pb-24"
  >
    <div class="px-6 pt-4 pb-4 border-b border-gray-200 flex items-center gap-4">
      <button @click="navigateToPage('home')" class="p-2 hover:bg-gray-100 rounded-full">
        <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15 19l-7-7 7-7"/>
        </svg>
      </button>
      <h1 class="text-xl font-bold flex-1">Lists</h1>
      <button @click="showCreateListModal = true" class="text-gray-400 hover:text-gray-600">
        <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <line x1="12" y1="5" x2="12" y2="19" stroke-width="2"/>
          <line x1="5" y1="12" x2="19" y2="12" stroke-width="2"/>
        </svg>
      </button>
    </div>
    <div class="px-3 md:px-6 py-4 space-y-4">
      <!-- Favorite actors -->
      <div
        class="bg-white border border-gray-200 rounded-2xl p-4 md:p-6 hover:border-gray-400 hover:shadow-md transition-all cursor-pointer"
        @click="openActors"
      >
        <div class="flex items-center justify-between gap-4" :class="{ 'mb-4': favoritePeople.length }">
          <div class="flex-1 min-w-0">
            <p class="text-lg md:text-xl font-bold text-gray-900 truncate">Actors</p>
            <p class="text-sm text-gray-500 mt-1">
              {{ favoritePeople.length ? `${favoritePeople.length} ${favoritePeople.length === 1 ? 'actor' : 'actors'}` : 'Tap to search and add actors' }}
              <span v-if="actorsWithNew > 0" class="ml-1 font-bold text-yellow-600">· {{ actorsWithNew }} with new titles</span>
            </p>
          </div>
          <svg class="w-5 h-5 text-gray-400" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 5l7 7-7 7"/>
          </svg>
        </div>
        <div v-if="favoritePeople.length" class="flex gap-2 overflow-x-auto scrollbar-hide">
          <button
            v-for="person in favoritePeople.slice(0, 20)"
            :key="person.id"
            class="relative flex-shrink-0 w-[110px] md:w-[200px] text-left hover:opacity-90 transition-opacity"
            :title="`Open ${person.name}`"
            @click.stop="openPersonDetails(person)"
          >
            <span
              v-if="person.reviewed_at && (actorNewCounts[person.id] ?? 0) > 0"
              class="absolute top-1 left-1 h-6 px-1.5 flex items-center rounded-full bg-yellow-400 text-black text-xs font-bold shadow ring-2 ring-white animate-pulse"
            >
              {{ actorNewCounts[person.id] }} new
            </span>
            <img
              v-if="person.profile_path"
              :src="`${TMDB_IMG}w185${person.profile_path}`"
              :alt="person.name"
              class="w-full aspect-[2/3] object-cover rounded-lg bg-gray-200"
            />
            <div v-else class="w-full aspect-[2/3] rounded-lg bg-gray-200" />
            <p class="mt-1 text-xs md:text-sm font-semibold text-gray-800 truncate">{{ person.name }}</p>
          </button>
        </div>
      </div>

      <div v-if="userLists.length > 0" class="space-y-4">
        <div
          v-for="list in userLists"
          :key="list.list_id"
          class="bg-white border border-gray-200 rounded-2xl p-4 md:p-6 hover:border-gray-400 hover:shadow-md transition-all cursor-pointer"
          @click="viewList(list)"
        >
          <div class="flex items-center justify-between gap-4 mb-4">
            <div class="flex-1 min-w-0">
              <p class="text-lg md:text-xl font-bold text-gray-900 truncate">{{ list.name }}</p>
              <p class="text-sm text-gray-500 mt-1">{{ list.item_count }} items</p>
            </div>
            <div class="flex items-center gap-2 text-gray-400" @click.stop>
              <button @click="openRenameList(list)" class="p-2 rounded-full hover:bg-gray-100" title="Rename">
                <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M11 5H6a2 2 0 00-2 2v11a2 2 0 002 2h11a2 2 0 002-2v-5m-1.414-9.414a2 2 0 112.828 2.828L11.828 15H9v-2.828l8.586-8.586z"/>
                </svg>
              </button>
              <button @click="listToDelete = list; showDeleteListConfirm = true" class="p-2 rounded-full hover:bg-gray-100" title="Delete">
                <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16"/>
                </svg>
              </button>
            </div>
          </div>
          <div v-if="listPreviewItems[list.list_id] && listPreviewItems[list.list_id].length > 0" class="flex gap-2 overflow-x-auto scrollbar-hide">
            <div v-for="item in listPreviewItems[list.list_id]" :key="item.media_id" class="relative flex-shrink-0">
              <img
                :src="item.poster_path ? `${TMDB_IMG}w185${item.poster_path}` : 'https://via.placeholder.com/100x150?text=No+Image'"
                :alt="item.title"
                class="w-[110px] h-[165px] md:w-[200px] md:h-[300px] object-cover rounded-lg"
              />
              <PosterActions :media-id="item.media_id" :release-date="item.release_date" :media-type="item.media_type" :title="item.title" />
            </div>
          </div>
        </div>
      </div>
      <div v-else class="text-center text-gray-400 py-10">
        <p>No lists yet. Tap + to create one.</p>
      </div>

      <!-- Genres (automatic, from your library) -->
      <div v-if="genres.length" class="pt-6">
        <div class="flex items-baseline justify-between mb-3">
          <h2 class="text-lg md:text-xl font-bold text-gray-900">Genres</h2>
          <span class="text-xs text-gray-500">Automatic · from your library</span>
        </div>
        <div class="grid grid-cols-2 md:grid-cols-3 lg:grid-cols-4 gap-3">
          <button
            v-for="g in genres"
            :key="g.name"
            @click="openGenre(g.name)"
            class="text-left bg-gray-50 border border-gray-200 rounded-2xl p-3 hover:border-gray-400 hover:shadow-sm transition-all"
          >
            <div class="flex -space-x-6 mb-3 h-[84px] overflow-hidden">
              <img
                v-for="p in g.preview.slice(0, 4)"
                :key="p.media_id"
                :src="p.poster_path ? `${TMDB_IMG}w185${p.poster_path}` : 'https://via.placeholder.com/100x150?text=No+Image'"
                :alt="p.title"
                class="w-14 h-[84px] object-cover rounded-lg ring-2 ring-white shadow"
              />
            </div>
            <p class="font-bold text-gray-900 truncate">{{ genreAr(g.name) }}</p>
            <p class="text-xs text-gray-500">{{ g.count }} titles · {{ g.movies }} movies · {{ g.shows }} TV</p>
          </button>
        </div>
      </div>
    </div>
  </div>
</template>
