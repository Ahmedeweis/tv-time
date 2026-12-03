<script setup lang="ts">
import { useAppState } from '../composables/useAppState';

const {
  currentPage,
  navigateToPage,
} = useAppState();
</script>
<template>
  <div class="fixed bottom-0 left-0 right-0 bg-white border-t border-gray-200 flex justify-around items-center py-3 z-50">
    <button
      @click="navigateToPage('home')"
      :class="currentPage === 'home' ? 'text-blue-600' : 'text-gray-400'"
      class="flex flex-col items-center gap-1 hover:text-gray-600 transition-colors"
    >
      <svg class="w-7 h-7" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <rect x="3" y="4" width="18" height="18" rx="2" ry="2" stroke-width="2"/>
        <line x1="16" y1="2" x2="16" y2="6" stroke-width="2"/>
        <line x1="8" y1="2" x2="8" y2="6" stroke-width="2"/>
        <line x1="3" y1="10" x2="21" y2="10" stroke-width="2"/>
      </svg>
      <span class="text-xs font-medium">Movies</span>
    </button>
    <button
      @click="navigateToPage('shows')"
      :class="currentPage === 'shows' ? 'text-blue-600' : 'text-gray-400'"
      class="flex flex-col items-center gap-1 hover:text-gray-600 transition-colors"
    >
      <svg class="w-7 h-7" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <rect x="2" y="2" width="20" height="20" rx="2.18" ry="2.18" stroke-width="2"/>
        <line x1="7" y1="2" x2="7" y2="22" stroke-width="2"/>
        <polygon points="17,2 17,9 12,7 7,9 7,2" fill="currentColor" stroke-width="0"/>
      </svg>
      <span class="text-xs font-medium">Shows</span>
    </button>
    <button
      @click="navigateToPage('lists')"
      :class="currentPage === 'lists' ? 'text-blue-600' : 'text-gray-400'"
      class="flex flex-col items-center gap-1 hover:text-gray-600 transition-colors"
    >
      <svg class="w-7 h-7" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <rect x="3" y="4" width="18" height="18" rx="2" ry="2" stroke-width="2"/>
        <line x1="16" y1="2" x2="16" y2="6" stroke-width="2"/>
        <line x1="8" y1="2" x2="8" y2="6" stroke-width="2"/>
        <line x1="3" y1="10" x2="21" y2="10" stroke-width="2"/>
      </svg>
      <span class="text-xs font-medium">Lists</span>
    </button>
    <button
      @click="navigateToPage('discover')"
      :class="currentPage === 'discover' ? 'text-blue-600' : 'text-gray-400'"
      class="flex flex-col items-center gap-1 hover:text-gray-600 transition-colors"
    >
      <svg class="w-7 h-7" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <circle cx="11" cy="11" r="8" stroke-width="2"/>
        <line x1="21" y1="21" x2="16.65" y2="16.65" stroke-width="2"/>
      </svg>
      <span class="text-xs font-medium">Discover</span>
    </button>
    <button
      @click="navigateToPage('profile')"
      :class="currentPage === 'profile' ? 'text-blue-600' : 'text-gray-400'"
      class="flex flex-col items-center gap-1 hover:text-gray-600 transition-colors"
    >
      <svg class="w-7 h-7" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path d="M20 21v-2a4 4 0 0 0-4-4H8a4 4 0 0 0-4 4v2" stroke-width="2"/>
        <circle cx="12" cy="7" r="4" stroke-width="2"/>
      </svg>
      <span class="text-xs font-medium">Profile</span>
    </button>
    </div>
</template>
