<script setup lang="ts">
import { computed } from 'vue';
import { useAppState } from '../composables/useAppState';

// Quick actions on a movie poster, without opening the movie (parent must be `relative`):
// download on the top-right, watched eye on the top-left.
// Each stays hidden until the poster is hovered, unless it is already on.
const props = withDefaults(defineProps<{
  mediaId: number;
  mediaType?: string;
  title?: string;
  releaseDate?: string | null;
  // Download sits one slot down when the corner is taken by another button
  below?: boolean;
  // No eye where it adds nothing: unreleased movies, and rows that only list watched movies
  hideWatch?: boolean;
}>(), { mediaType: 'movie' });

const {
  isDownloaded,
  toggleDownloaded,
  isWatched,
  askWatchConfirm,
  selectedMovies,
  selectedMovieIds,
  toggleMovieSelection,
} = useAppState();

const downloaded = computed(() => isDownloaded(props.mediaId, props.mediaType));
const watched = computed(() => isWatched(props.mediaId));
const selected = computed(() => selectedMovieIds.value.has(props.mediaId));
// Once a selection has started, every circle stays visible so picking more is easy
const selecting = computed(() => selectedMovies.value.length > 0);
</script>
<template>
  <template v-if="mediaType === 'movie'">
    <button
      v-if="!hideWatch"
      class="absolute top-1 left-1 w-5 h-5 rounded-full shadow flex items-center justify-center text-white transition-all"
      :class="watched ? 'bg-green-500' : 'poster-action-idle bg-gray-400 hover:bg-green-500'"
      :title="watched ? 'Watched' : 'Mark as watched'"
      :aria-label="watched ? 'Watched' : 'Mark as watched'"
      @click.stop="askWatchConfirm(mediaId, title)"
    >
      <svg class="w-3.5 h-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M2.458 12C3.732 7.943 7.523 5 12 5c4.478 0 8.268 2.943 9.542 7-1.274 4.057-5.064 7-9.542 7-4.477 0-8.268-2.943-9.542-7z"/>
        <circle cx="12" cy="12" r="3" stroke-width="2.5"/>
      </svg>
    </button>
    <button
      class="absolute left-1 w-5 h-5 rounded-full shadow flex items-center justify-center text-white transition-all"
      :class="[
        hideWatch ? 'top-1' : 'top-7',
        selected ? 'bg-blue-500' : 'bg-gray-400 hover:bg-blue-500',
        { 'poster-action-idle': !selected && !selecting },
      ]"
      :title="selected ? 'Remove from selection' : 'Select'"
      :aria-label="selected ? 'Remove from selection' : 'Select'"
      @click.stop="toggleMovieSelection(mediaId, title ?? '', releaseDate)"
    >
      <svg class="w-3.5 h-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <polyline points="20 6 9 17 4 12" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>
      </svg>
    </button>
    <button
      class="absolute right-1 w-5 h-5 rounded-full shadow flex items-center justify-center text-white transition-all"
      :class="[below ? 'top-9' : 'top-1', downloaded ? 'bg-yellow-400' : 'poster-action-idle bg-gray-400 hover:bg-yellow-400']"
      :title="downloaded ? 'Downloaded' : 'Mark as downloaded'"
      :aria-label="downloaded ? 'Downloaded' : 'Mark as downloaded'"
      @click.stop="toggleDownloaded(mediaId)"
    >
      <svg class="w-3.5 h-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M12 4v12m0 0l-6-6m6 6l6-6M5 21h14"/>
      </svg>
    </button>
  </template>
</template>
