<script setup lang="ts">
import { ref, computed, watch, onMounted } from 'vue';
import { useAppState } from '../composables/useAppState';
import PosterActions from '../components/PosterActions.vue';
import { genreAr } from '../genreNames';

const {
  listViewPageContainerRef,
  selectedList,
  selectedListItems,
  openMediaDetails,
  removeMediaFromList,
  goBackToLists,
  isDownloaded,
  isWatched,
  invoke,
  loadLists,
  TMDB_IMG,
} = useAppState();

// --- Genre link: suggest library titles of that genre that are not in the list yet ---
interface LibItem { media_id: number; title: string; poster_path: string | null; media_type: string; release_date: string | null }
const allGenres = ref<string[]>([]);
const genreItems = ref<LibItem[]>([]);
const addingIds = ref<Set<number>>(new Set());
const listGenre = computed(() => selectedList.value?.genre || '');

const loadGenreItems = async () => {
  if (!listGenre.value) { genreItems.value = []; return; }
  try {
    // Titles already filed in any list are not suggested again
    genreItems.value = (await invoke('get_library_by_genre', { genre: listGenre.value, excludeListed: true })) as LibItem[];
  } catch (e) {
    console.error('Load genre items failed:', e);
  }
};
const allSuggestions = computed(() => {
  const inList = new Set(selectedListItems.value.map(i => i.media_id));
  return genreItems.value.filter(i => !inList.has(i.media_id));
});
// Type filter for suggestions, default Movies
type SuggestionType = 'movie' | 'tv' | 'all';
const SUGGESTION_TYPE_KEY = 'listView.suggestionType';
const suggestionType = ref<SuggestionType>((() => {
  try {
    const v = localStorage.getItem(SUGGESTION_TYPE_KEY);
    return v === 'tv' || v === 'all' ? v : 'movie';
  } catch { return 'movie'; }
})());
const setSuggestionType = (t: SuggestionType) => {
  suggestionType.value = t;
  try { localStorage.setItem(SUGGESTION_TYPE_KEY, t); } catch {}
};
const isTv = (i: LibItem) => i.media_type === 'tv';
const typeFilters = computed(() => [
  { key: 'movie' as const, label: 'Movies', count: allSuggestions.value.filter(i => !isTv(i)).length },
  { key: 'tv' as const, label: 'TV', count: allSuggestions.value.filter(isTv).length },
  { key: 'all' as const, label: 'All', count: allSuggestions.value.length },
]);
const typedSuggestions = computed(() =>
  suggestionType.value === 'all'
    ? allSuggestions.value
    : allSuggestions.value.filter(i => isTv(i) === (suggestionType.value === 'tv'))
);
const watchedSuggestionCount = computed(() => typedSuggestions.value.filter(i => isWatched(i.media_id)).length);
const suggestionFilters = computed(() => [
  { key: 'unwatched' as const, label: 'Unwatched', count: typedSuggestions.value.length - watchedSuggestionCount.value },
  { key: 'watched' as const, label: 'Watched', count: watchedSuggestionCount.value },
  { key: 'all' as const, label: 'All', count: typedSuggestions.value.length },
]);
const suggestions = computed(() => {
  if (suggestionFilter.value === 'all') return typedSuggestions.value;
  const wantWatched = suggestionFilter.value === 'watched';
  return typedSuggestions.value.filter(i => isWatched(i.media_id) === wantWatched);
});
const changeGenre = async (event: Event) => {
  if (!selectedList.value) return;
  const genre = (event.target as HTMLSelectElement).value || null;
  try {
    await invoke('set_list_genre', { listId: selectedList.value.list_id, genre });
    selectedList.value.genre = genre;
    await loadGenreItems();
    loadLists();
  } catch (e) {
    console.error('Set list genre failed:', e);
  }
};
// Removing a title may make it a suggestion again (if it is in no other list)
const removeFromThisList = async (mediaId: number) => {
  await removeMediaFromList(mediaId);
  await loadGenreItems();
};
const addSuggestion = async (item: LibItem) => {
  if (!selectedList.value || addingIds.value.has(item.media_id)) return;
  addingIds.value = new Set(addingIds.value).add(item.media_id);
  try {
    await invoke('add_to_list', { listId: selectedList.value.list_id, mediaId: item.media_id, mediaType: item.media_type });
    selectedListItems.value = (await invoke('get_list_items', { listId: selectedList.value.list_id })) as any[];
    selectedList.value.item_count = selectedListItems.value.length;
    loadLists();
  } catch (e) {
    console.error('Add suggestion failed:', e);
  } finally {
    const next = new Set(addingIds.value);
    next.delete(item.media_id);
    addingIds.value = next;
  }
};
onMounted(async () => {
  try { allGenres.value = (await invoke('get_all_genres')) as string[]; } catch {}
  loadGenreItems();
});
watch(() => selectedList.value?.list_id, loadGenreItems);

// "Downloaded" filter: downloaded titles first, the rest greyed out underneath.
// Items already come sorted by release date (newest first) from the backend.
const DOWNLOADED_FILTER_KEY = 'listView.downloadedFirst';
const readFilter = () => {
  try { return localStorage.getItem(DOWNLOADED_FILTER_KEY) === '1'; } catch { return false; }
};
const downloadedFirst = ref(readFilter());
const toggleDownloadedFirst = () => {
  downloadedFirst.value = !downloadedFirst.value;
  try { localStorage.setItem(DOWNLOADED_FILTER_KEY, downloadedFirst.value ? '1' : '0'); } catch {}
};
const isItemDownloaded = (item: any) => isDownloaded(item.media_id, item.media_type);
const downloadedCount = computed(() => selectedListItems.value.filter(isItemDownloaded).length);
// Suggestions filter (the list itself is never filtered). Default "unwatched":
// watched titles left out of a list are usually left out on purpose.
type SuggestionFilter = 'unwatched' | 'watched' | 'all';
const SUGGESTION_FILTER_KEY = 'listView.suggestionFilter';
const suggestionFilter = ref<SuggestionFilter>((() => {
  try {
    const v = localStorage.getItem(SUGGESTION_FILTER_KEY);
    return v === 'watched' || v === 'all' ? v : 'unwatched';
  } catch { return 'unwatched'; }
})());
const setSuggestionFilter = (f: SuggestionFilter) => {
  suggestionFilter.value = f;
  try { localStorage.setItem(SUGGESTION_FILTER_KEY, f); } catch {}
};
const visibleItems = computed(() => {
  const items = selectedListItems.value;
  if (!downloadedFirst.value) return items;
  return [...items.filter(isItemDownloaded), ...items.filter(i => !isItemDownloaded(i))];
});
const isDimmed = (item: any) => downloadedFirst.value && !isItemDownloaded(item);
</script>
<template>
  <div
    v-if="selectedList"
    ref="listViewPageContainerRef"
    class="-mx-6 h-screen overflow-y-auto pb-24"
  >
    <div class="px-3 md:px-6 pt-4 pb-4 border-b border-gray-200 flex flex-wrap items-center gap-2 md:gap-4">
      <button @click="goBackToLists" class="p-2 hover:bg-gray-100 rounded-full">
        <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15 19l-7-7 7-7"/>
        </svg>
      </button>
      <h1 class="text-xl font-bold flex-1 min-w-0 truncate">{{ selectedList.name }}</h1>
      <button
        @click="toggleDownloadedFirst"
        :class="[
          'flex items-center gap-2 px-3 py-1.5 rounded-full text-sm border transition-colors',
          downloadedFirst ? 'bg-gray-900 text-white border-gray-900' : 'bg-white text-gray-700 border-gray-300 hover:bg-gray-100'
        ]"
        title="Show downloaded titles first"
      >
        <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 4v12m0 0l-4-4m4 4l4-4M4 20h16"/>
        </svg>
        Downloaded
        <span :class="downloadedFirst ? 'text-gray-300' : 'text-gray-400'">{{ downloadedCount }}</span>
      </button>
      <select
        :value="listGenre"
        @change="changeGenre"
        class="px-3 py-1.5 rounded-full text-sm border border-gray-300 bg-white text-gray-700 max-w-[11rem]"
        title="Genre of this list (used for suggestions)"
      >
        <option value="">بدون تصنيف</option>
        <option v-for="g in allGenres" :key="g" :value="g">{{ genreAr(g) }}</option>
      </select>
      <span class="text-sm text-gray-500">{{ selectedList.item_count }} items</span>
    </div>
    <div class="px-3 md:px-6 py-4">
      <div v-if="visibleItems.length > 0" class="grid grid-cols-3 sm:grid-cols-5 md:grid-cols-7 lg:grid-cols-10 gap-3">
        <div
          v-for="item in visibleItems"
          :key="item.media_id"
          :class="['cursor-pointer relative transition', isDimmed(item) ? 'grayscale opacity-40 hover:opacity-70' : '']"
          @click="openMediaDetails({ id: item.media_id, media_type: item.media_type, title: item.title, poster_path: item.poster_path }, item.media_type)"
        >
          <img
            :src="item.poster_path ? `${TMDB_IMG}w185${item.poster_path}` : 'https://via.placeholder.com/200x300?text=No+Image'"
            :alt="item.title"
            class="w-full aspect-[2/3] object-cover rounded-xl"
          />
          <PosterActions :media-id="item.media_id" :release-date="item.release_date" :media-type="item.media_type" :title="item.title" below />
          <button
            @click.stop="removeFromThisList(item.media_id)"
            class="absolute -top-2 -right-2 w-6 h-6 bg-red-500 text-white rounded-full flex items-center justify-center z-10"
          >
            <svg class="w-3 h-3" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <line x1="18" y1="6" x2="6" y2="18" stroke-width="2"/>
              <line x1="6" y1="6" x2="18" y2="18" stroke-width="2"/>
            </svg>
          </button>
        </div>
      </div>
      <div v-else class="text-center text-gray-400 py-10">
        <!-- <p>This list is empty.</p> -->
      </div>

      <!-- Suggestions from the library (separate from the grey "not downloaded" look) -->
      <div v-if="listGenre && allSuggestions.length" class="mt-8 border-2 border-dashed border-gray-300 rounded-2xl p-3 md:p-4">
        <div class="flex flex-wrap items-center justify-between gap-2 mb-3">
          <h2 class="font-bold text-gray-900">In your library, not in this list <span class="text-gray-400 font-semibold">({{ suggestions.length }})</span></h2>
          <div class="flex flex-wrap gap-2">
          <div class="flex gap-1 p-1 bg-gray-100 rounded-full">
            <button
              v-for="t in typeFilters"
              :key="t.key"
              @click="setSuggestionType(t.key)"
              :class="[
                'px-3 py-1 rounded-full text-sm font-semibold transition-colors',
                suggestionType === t.key ? 'bg-white text-gray-900 shadow' : 'text-gray-500 hover:text-gray-800'
              ]"
            >
              {{ t.label }} <span class="opacity-50">{{ t.count }}</span>
            </button>
          </div>
          <div class="flex gap-1 p-1 bg-gray-100 rounded-full">
            <button
              v-for="f in suggestionFilters"
              :key="f.key"
              @click="setSuggestionFilter(f.key)"
              :class="[
                'px-3 py-1 rounded-full text-sm font-semibold transition-colors',
                suggestionFilter === f.key ? 'bg-white text-gray-900 shadow' : 'text-gray-500 hover:text-gray-800'
              ]"
            >
              {{ f.label }} <span class="opacity-50">{{ f.count }}</span>
            </button>
          </div>
          </div>
        </div>
        <p v-if="suggestions.length === 0" class="text-center text-sm text-gray-400 py-4">
          Nothing {{ suggestionFilter === 'all' ? '' : suggestionFilter }} left to add from {{ listGenre }}.
        </p>
        <div class="grid grid-cols-3 sm:grid-cols-5 md:grid-cols-7 lg:grid-cols-10 gap-3">
          <div
            v-for="item in suggestions"
            :key="item.media_id"
            class="cursor-pointer relative"
            @click="openMediaDetails({ id: item.media_id, media_type: item.media_type, title: item.title, poster_path: item.poster_path }, item.media_type)"
          >
            <img
              :src="item.poster_path ? `${TMDB_IMG}w185${item.poster_path}` : 'https://via.placeholder.com/200x300?text=No+Image'"
              :alt="item.title"
              class="w-full aspect-[2/3] object-cover rounded-xl"
            />
            <button
              @click.stop="addSuggestion(item)"
              :disabled="addingIds.has(item.media_id)"
              class="absolute -top-2 -right-2 w-7 h-7 bg-green-600 hover:bg-green-700 disabled:opacity-50 text-white rounded-full flex items-center justify-center z-10 shadow"
              title="Add to this list"
            >
              <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <line x1="12" y1="5" x2="12" y2="19" stroke-width="2.5"/>
                <line x1="5" y1="12" x2="19" y2="12" stroke-width="2.5"/>
              </svg>
            </button>
            <p class="text-xs mt-1 truncate text-gray-700">{{ item.title }}</p>
          </div>
        </div>
      </div>
      <p v-else-if="listGenre && genreItems.length" class="mt-8 text-center text-sm text-gray-400">
        Everything {{ listGenre }} in your library is already in this list.
      </p>
    </div>
  </div>
</template>
