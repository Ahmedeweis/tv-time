<script setup lang="ts">
import { useAppState } from '../composables/useAppState';
import { useCopyFeedback } from '../composables/useCopyFeedback';
import { useFavoritePeople } from '../composables/useFavoritePeople';
import ScrollRow from './ScrollRow.vue';
import { onMounted } from 'vue';

// Actors with photo, name and role. `people` are TMDB cast or guest_stars entries.
// Photo opens the actor's page, name copies it, the corner button adds to the Actors list.
defineProps<{ people: any[] }>();

const { openPersonDetails, TMDB_IMG } = useAppState();
const { copiedKey, copy } = useCopyFeedback();
const { ids: favoritePeopleIds, loaded, load, toggle } = useFavoritePeople();
onMounted(() => {
  if (!loaded.value) load();
});
</script>
<template>
  <ScrollRow>
    <div
      v-for="person in people"
      :key="person.credit_id || person.id"
      class="flex-shrink-0 w-24"
    >
      <div class="relative">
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
        <!-- + adds to the Actors list, the green check removes -->
        <button
          @click="toggle(person)"
          :class="[
            'absolute top-1 right-1 w-6 h-6 flex items-center justify-center rounded shadow transition-colors',
            favoritePeopleIds.has(person.id) ? 'bg-green-500 hover:bg-green-600 text-white' : 'bg-yellow-400 hover:bg-yellow-500 text-black',
          ]"
          :title="favoritePeopleIds.has(person.id) ? `Remove ${person.name} from Actors` : `Add ${person.name} to Actors`"
          :aria-label="favoritePeopleIds.has(person.id) ? `Remove ${person.name} from Actors` : `Add ${person.name} to Actors`"
        >
          <svg v-if="favoritePeopleIds.has(person.id)" class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M5 13l4 4L19 7"/>
          </svg>
          <svg v-else class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M12 4v16m8-8H4"/>
          </svg>
        </button>
      </div>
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
