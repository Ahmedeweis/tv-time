<script setup lang="ts">
import { onMounted, onBeforeUnmount } from 'vue';
import { useAppState } from '../composables/useAppState';
import { useFavoritePeople } from '../composables/useFavoritePeople';

// Asks before an actor is removed from the Actors list (from any page)
const { TMDB_IMG } = useAppState();
const { pendingRemoval, confirmRemove, cancelRemove } = useFavoritePeople();

// While open, Enter confirms and Esc/Backspace cancel. Captured first so the
// app's own shortcuts (Back, Enter = add to library) don't also fire.
const onKey = (e: KeyboardEvent) => {
  if (!pendingRemoval.value) return;
  if (e.key === 'Escape' || e.key === 'Backspace') cancelRemove();
  else if (e.key === 'Enter') confirmRemove();
  else return;
  e.preventDefault();
  e.stopPropagation();
};
onMounted(() => window.addEventListener('keydown', onKey, true));
onBeforeUnmount(() => window.removeEventListener('keydown', onKey, true));
</script>
<template>
  <div
    v-if="pendingRemoval"
    class="fixed inset-0 bg-black/50 z-[70] flex items-center justify-center p-4"
    @click.self="cancelRemove"
  >
    <div class="bg-white rounded-lg p-6 max-w-sm w-full" role="dialog" aria-modal="true">
      <div class="flex items-center gap-4 mb-4">
        <img
          v-if="pendingRemoval.profile_path"
          :src="`${TMDB_IMG}w185${pendingRemoval.profile_path}`"
          :alt="pendingRemoval.name"
          class="w-14 aspect-[2/3] object-cover rounded-md bg-gray-200 flex-shrink-0"
        />
        <h3 class="text-lg font-bold text-gray-900">Remove {{ pendingRemoval.name }}?</h3>
      </div>
      <p class="text-gray-600 text-sm mb-6">They will be removed from your Actors list. You can add them again anytime.</p>
      <div class="flex gap-3">
        <button
          @click="cancelRemove"
          class="flex-1 bg-gray-200 hover:bg-gray-300 text-black font-semibold py-3 rounded-lg cursor-pointer text-sm"
        >
          Cancel
        </button>
        <button
          @click="confirmRemove"
          class="flex-1 bg-red-500 hover:bg-red-600 text-white font-semibold py-3 rounded-lg cursor-pointer text-sm"
        >
          Remove
        </button>
      </div>
    </div>
  </div>
</template>
