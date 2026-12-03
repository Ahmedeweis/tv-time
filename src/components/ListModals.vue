<script setup lang="ts">
import { useAppState } from '../composables/useAppState';

const {
  userLists,
  showCreateListModal,
  showRenameListModal,
  showDeleteListConfirm,
  showAddToListModal,
  newListName,
  renameListName,
  listToRename,
  listToDelete,
  createNewList,
  confirmRenameList,
  confirmDeleteList,
  toggleMediaInList,
  mediaInListIds,
  isCurrentMediaInAnyList,
  watchConfirm,
  confirmWatch,
} = useAppState();
</script>
<template>
  <div v-if="showCreateListModal" class="fixed inset-0 bg-black/50 z-50 flex items-center justify-center p-4">
    <div class="bg-white rounded-lg p-6 max-w-sm w-full">
      <h3 class="text-lg font-bold mb-4">Create New List</h3>
      <input
        v-model="newListName"
        type="text"
        placeholder="List name..."
        maxlength="50"
        class="w-full border border-gray-300 rounded-lg px-3 py-2 mb-4 focus:outline-none focus:ring-2 focus:ring-yellow-400"
        @keyup.enter="createNewList"
      />
      <div class="flex gap-3">
        <button @click="showCreateListModal = false; newListName = ''" class="flex-1 bg-gray-200 hover:bg-gray-300 text-black font-semibold py-3 rounded-lg">Cancel</button>
        <button @click="createNewList" class="flex-1 bg-yellow-400 hover:bg-yellow-500 text-black font-semibold py-3 rounded-lg">Create</button>
      </div>
    </div>
  </div>
  <!-- Rename List Modal -->
  <div v-if="showRenameListModal" class="fixed inset-0 bg-black/50 z-50 flex items-center justify-center p-4">
    <div class="bg-white rounded-lg p-6 max-w-sm w-full">
      <h3 class="text-lg font-bold mb-4">Rename List</h3>
      <input
        v-model="renameListName"
        type="text"
        placeholder="List name..."
        maxlength="50"
        class="w-full border border-gray-300 rounded-lg px-3 py-2 mb-4 focus:outline-none focus:ring-2 focus:ring-yellow-400"
        @keyup.enter="confirmRenameList"
      />
      <div class="flex gap-3">
        <button @click="showRenameListModal = false; listToRename = null" class="flex-1 bg-gray-200 hover:bg-gray-300 text-black font-semibold py-3 rounded-lg">Cancel</button>
        <button @click="confirmRenameList" class="flex-1 bg-yellow-400 hover:bg-yellow-500 text-black font-semibold py-3 rounded-lg">Save</button>
      </div>
    </div>
  </div>
  <!-- Delete List Confirmation -->
  <div v-if="showDeleteListConfirm" class="fixed inset-0 bg-black/50 z-50 flex items-center justify-center p-4">
    <div class="bg-white rounded-lg p-6 max-w-sm w-full">
      <h3 class="text-lg font-bold mb-4">Delete List?</h3>
      <p class="text-gray-600 mb-6">Are you sure you want to delete "{{ listToDelete?.name }}"? This cannot be undone.</p>
      <div class="flex gap-3">
        <button @click="showDeleteListConfirm = false; listToDelete = null" class="flex-1 bg-gray-200 hover:bg-gray-300 text-black font-semibold py-3 rounded-lg">Cancel</button>
        <button @click="confirmDeleteList" class="flex-1 bg-red-500 hover:bg-red-600 text-white font-semibold py-3 rounded-lg">Delete</button>
      </div>
    </div>
  </div>
  <!-- Add to List Modal (from details page) -->
  <div v-if="showAddToListModal" class="fixed inset-0 bg-black/70 z-50 flex items-center justify-center p-4 backdrop-blur-sm">
    <div class="bg-neutral-900 border border-neutral-800 rounded-xl p-6 max-w-sm w-full max-h-[80vh] overflow-y-auto shadow-2xl">
      <div class="flex items-center justify-between mb-4">
        <h3 class="text-xl font-bold text-white">Add to List</h3>
        <button @click="showAddToListModal = false" class="w-8 h-8 rounded-full flex items-center justify-center text-gray-400 hover:text-white hover:bg-white/10 transition-colors">
          <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <line x1="18" y1="6" x2="6" y2="18" stroke-width="2"/>
            <line x1="6" y1="6" x2="18" y2="18" stroke-width="2"/>
          </svg>
        </button>
      </div>
      <div v-if="isCurrentMediaInAnyList" class="mb-4 px-3 py-2 rounded-lg border border-yellow-400/30 bg-yellow-400/10 text-yellow-300 text-sm flex items-center gap-2">
        <svg class="w-4 h-4 flex-shrink-0" fill="currentColor" viewBox="0 0 24 24">
          <path d="M9 16.17L4.83 12l-1.42 1.41L9 19 21 7l-1.41-1.41z"/>
        </svg>
        <span>In {{ mediaInListIds.size }} of your list{{ mediaInListIds.size === 1 ? '' : 's' }}</span>
      </div>
      <div v-if="userLists.length > 0" class="space-y-2 mb-4">
        <button
          v-for="list in userLists"
          :key="list.list_id"
          @click="toggleMediaInList(list.list_id)"
          class="w-full text-left p-4 rounded-xl border-2 transition-all duration-200 flex items-center justify-between gap-3"
          :class="mediaInListIds.has(list.list_id)
            ? 'border-yellow-400 bg-yellow-400/10 text-yellow-300 hover:bg-yellow-400/20'
            : 'border-neutral-700 bg-neutral-800/50 text-white hover:border-neutral-500 hover:bg-neutral-800'"
        >
          <div class="flex-1 min-w-0">
            <div class="flex items-center gap-2">
              <p class="font-semibold truncate">{{ list.name }}</p>
              <span
                v-if="mediaInListIds.has(list.list_id)"
                class="inline-flex items-center gap-1 px-2 py-0.5 rounded-full text-xs font-bold bg-yellow-400 text-black"
              >
                <svg class="w-3 h-3" fill="currentColor" viewBox="0 0 24 24">
                  <path d="M9 16.17L4.83 12l-1.42 1.41L9 19 21 7l-1.41-1.41z"/>
                </svg>
                In List
              </span>
            </div>
            <p class="text-xs mt-1" :class="mediaInListIds.has(list.list_id) ? 'text-yellow-200/70' : 'text-gray-400'">{{ list.item_count }} items</p>
          </div>
          <div
            class="flex-shrink-0 w-8 h-8 rounded-full flex items-center justify-center border-2"
            :class="mediaInListIds.has(list.list_id)
              ? 'border-yellow-400 bg-yellow-400 text-black'
              : 'border-neutral-600 bg-neutral-900 text-neutral-500'"
          >
            <svg v-if="mediaInListIds.has(list.list_id)" class="w-4 h-4" fill="currentColor" viewBox="0 0 24 24">
              <path d="M9 16.17L4.83 12l-1.42 1.41L9 19 21 7l-1.41-1.41z"/>
            </svg>
            <svg v-else class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <line x1="12" y1="5" x2="12" y2="19" stroke-width="2.5"/>
              <line x1="5" y1="12" x2="19" y2="12" stroke-width="2.5"/>
            </svg>
          </div>
        </button>
      </div>
      <div v-else class="text-center text-gray-400 py-6 mb-4">
        <svg class="w-12 h-12 mx-auto mb-3 opacity-50" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <rect x="3" y="4" width="18" height="18" rx="2" ry="2" stroke-width="1.5"/>
          <line x1="16" y1="2" x2="16" y2="6" stroke-width="1.5"/>
          <line x1="8" y1="2" x2="8" y2="6" stroke-width="1.5"/>
          <line x1="3" y1="10" x2="21" y2="10" stroke-width="1.5"/>
        </svg>
        <p>No lists yet. Create one from your profile.</p>
      </div>
      <button @click="showAddToListModal = false" class="w-full bg-neutral-800 hover:bg-neutral-700 text-white font-semibold py-3 rounded-xl border border-neutral-700 transition-colors">Cancel</button>
    </div>
  </div>
  <!-- Confirm the eye button on a movie poster -->
  <div v-if="watchConfirm" class="fixed inset-0 bg-black/50 z-50 flex items-center justify-center p-4">
    <div class="bg-white rounded-lg p-6 max-w-sm w-full text-black">
      <h3 class="text-lg font-bold mb-4">{{ watchConfirm.watched ? 'Unmark as watched?' : 'Confirm watching?' }}</h3>
      <p class="text-gray-600 mb-6">
        {{ watchConfirm.watched ? 'Mark' : 'Did you watch' }}
        <span class="font-semibold">{{ watchConfirm.title || 'this movie' }}</span>{{ watchConfirm.watched ? ' as not watched?' : '?' }}
      </p>
      <div class="flex gap-3">
        <button @click="watchConfirm = null" class="flex-1 bg-gray-200 hover:bg-gray-300 text-black font-semibold py-3 rounded-lg">No</button>
        <button @click="confirmWatch" class="flex-1 bg-yellow-400 hover:bg-yellow-500 text-black font-semibold py-3 rounded-lg">Yes</button>
      </div>
    </div>
  </div>
</template>
