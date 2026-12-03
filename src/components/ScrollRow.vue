<script setup lang="ts">
import { ref, onMounted, onUnmounted, nextTick } from 'vue';

// Horizontal row with left/right arrow buttons. Items go in the default slot.
const rowRef = ref<HTMLElement | null>(null);
const canScrollLeft = ref(false);
const canScrollRight = ref(false);

const updateArrows = () => {
  const el = rowRef.value;
  if (!el) return;
  canScrollLeft.value = el.scrollLeft > 4;
  canScrollRight.value = el.scrollLeft + el.clientWidth < el.scrollWidth - 4;
};

const scrollByPage = (direction: 1 | -1) => {
  const el = rowRef.value;
  if (!el) return;
  el.scrollBy({ left: direction * el.clientWidth * 0.8, behavior: 'smooth' });
};

let resizeObserver: ResizeObserver | null = null;
onMounted(() => {
  nextTick(updateArrows);
  if (rowRef.value) {
    resizeObserver = new ResizeObserver(updateArrows);
    resizeObserver.observe(rowRef.value);
  }
});
onUnmounted(() => resizeObserver?.disconnect());
</script>
<template>
  <div class="relative group/row">
    <div ref="rowRef" class="flex gap-2 overflow-x-auto scrollbar-hide pb-1" @scroll="updateArrows">
      <slot />
    </div>
    <button
      v-show="canScrollLeft"
      @click="scrollByPage(-1)"
      aria-label="Scroll left"
      class="absolute left-1 top-1/2 -translate-y-1/2 z-10 w-9 h-9 rounded-full bg-white/90 hover:bg-white text-gray-800 shadow-md flex items-center justify-center opacity-0 group-hover/row:opacity-100 transition-opacity"
    >
      <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M15 19l-7-7 7-7"/>
      </svg>
    </button>
    <button
      v-show="canScrollRight"
      @click="scrollByPage(1)"
      aria-label="Scroll right"
      class="absolute right-1 top-1/2 -translate-y-1/2 z-10 w-9 h-9 rounded-full bg-white/90 hover:bg-white text-gray-800 shadow-md flex items-center justify-center opacity-0 group-hover/row:opacity-100 transition-opacity"
    >
      <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M9 5l7 7-7 7"/>
      </svg>
    </button>
  </div>
</template>
