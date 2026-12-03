<script setup lang="ts">
import { useAppState } from '../composables/useAppState';
import { useCopyFeedback } from '../composables/useCopyFeedback';
import ScrollRow from './ScrollRow.vue';

// Actors with photo, name and role. `people` are TMDB cast or guest_stars entries.
// Photo opens the actor's page, name copies it.
defineProps<{ people: any[] }>();

const { openPersonDetails, TMDB_IMG } = useAppState();
const { copiedKey, copy } = useCopyFeedback();
</script>
<template>
  <ScrollRow>
    <div
      v-for="person in people"
      :key="person.credit_id || person.id"
      class="flex-shrink-0 w-24"
    >
      <button
        class="block w-full cursor-pointer hover:opacity-90 transition-opacity"
        :title="`Open ${person.name}`"
        @click="openPersonDetails(person)"
      >
        <img
          v-if="person.profile_path"
          :src="`${TMDB_IMG}w185${person.profile_path}`"
          :alt="person.name"
          class="w-full aspect-[2/3] object-cover rounded-md bg-gray-200"
        />
        <div v-else class="w-full aspect-[2/3] rounded-md bg-gray-200" />
      </button>
      <button
        class="block w-full mt-1 text-left text-xs font-semibold truncate cursor-pointer"
        :class="copiedKey === person.id ? 'text-yellow-500' : 'text-gray-800 hover:text-blue-600'"
        :title="`Copy ${person.name}`"
        @click="copy(person.name, person.id)"
      >
        {{ copiedKey === person.id ? 'Copied' : person.name }}
      </button>
      <p class="text-xs text-gray-500 truncate" :title="person.character">{{ person.character }}</p>
    </div>
  </ScrollRow>
</template>
