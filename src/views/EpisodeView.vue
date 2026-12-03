<script setup lang="ts">
import { computed } from 'vue';
import { useAppState } from '../composables/useAppState';
import PeopleRow from '../components/PeopleRow.vue';

const {
  selectedMedia,
  selectedEpisode,
  closeEpisodeDetails,
  watchedEpisodes,
  toggleEpisode,
  getDaysUntilEpisode,
  TMDB_IMG,
} = useAppState();

const episode = computed(() => selectedEpisode.value);

const heroImage = computed(() => {
  if (episode.value.still_path) return `${TMDB_IMG}original${episode.value.still_path}`;
  if (selectedMedia.value.backdrop_path) return `${TMDB_IMG}w1280${selectedMedia.value.backdrop_path}`;
  return 'https://via.placeholder.com/1280x720?text=No+Image';
});

const code = computed(() =>
  `S${String(episode.value.season_number).padStart(2, '0')} | E${String(episode.value.episode_number).padStart(2, '0')}`
);

// air_date is a plain YYYY-MM-DD date, so format it in UTC to keep the same day
const airDateLabel = computed(() =>
  episode.value.air_date
    ? new Date(episode.value.air_date).toLocaleDateString('en-GB', { day: 'numeric', month: 'long', year: 'numeric', timeZone: 'UTC' })
    : 'Not announced'
);

const daysUntil = computed(() => getDaysUntilEpisode(episode.value.air_date));
const isUpcoming = computed(() => daysUntil.value !== null && daysUntil.value > 0);

const runtimeLabel = computed(() => {
  const minutes = episode.value.runtime;
  if (!minutes) return null;
  return minutes >= 60 ? `${Math.floor(minutes / 60)}h ${minutes % 60}m` : `${minutes}m`;
});

const isWatched = computed(() =>
  watchedEpisodes.value.has(`${episode.value.season_number}-${episode.value.episode_number}`)
);

const crewNames = (job: string) =>
  (episode.value.crew ?? []).filter((person: any) => person.job === job).map((person: any) => person.name).join(', ');
const directors = computed(() => crewNames('Director'));
const writers = computed(() => crewNames('Writer'));
</script>
<template>
  <div class="pb-24 -mx-6">
    <div class="relative">
      <img
        :src="heroImage"
        :alt="episode.name"
        class="w-full max-h-[45vh] aspect-video object-cover object-center"
      />
      <div class="absolute inset-0 bg-gradient-to-t from-black via-transparent to-transparent" />
      <button
        @click="closeEpisodeDetails"
        aria-label="Back"
        class="absolute top-20 left-4 p-2 bg-black/30 rounded-full"
      >
        <svg class="w-6 h-6 text-white" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15 19l-7-7 7-7"/>
        </svg>
      </button>
      <div class="absolute bottom-0 left-0 right-0 p-6">
        <p class="text-white/90 text-lg font-semibold">{{ selectedMedia.title || selectedMedia.name }} • {{ code }}</p>
        <h1 class="text-3xl font-bold text-white">{{ episode.name }}</h1>
      </div>
    </div>
    <div class="px-6 pt-6 space-y-6 bg-[#F6F6F6]">
      <div class="flex items-center justify-between gap-4 text-gray-500">
        <div class="flex items-center gap-4 flex-wrap">
          <div class="flex items-center gap-2">
            <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <rect x="3" y="4" width="18" height="18" rx="2" ry="2" stroke-width="2"/>
              <line x1="16" y1="2" x2="16" y2="6" stroke-width="2"/>
              <line x1="8" y1="2" x2="8" y2="6" stroke-width="2"/>
              <line x1="3" y1="10" x2="21" y2="10" stroke-width="2"/>
            </svg>
            <span>{{ airDateLabel }}</span>
            <span v-if="isUpcoming" class="font-semibold text-black">({{ daysUntil }} {{ daysUntil === 1 ? 'day' : 'days' }} left)</span>
          </div>
          <div v-if="runtimeLabel" class="flex items-center gap-2">
            <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <circle cx="12" cy="12" r="9" stroke-width="2"/>
              <polyline points="12 7 12 12 15 14" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
            </svg>
            <span>{{ runtimeLabel }}</span>
          </div>
          <div v-if="episode.vote_count > 0" class="flex items-center gap-2">
            <svg class="w-5 h-5 text-yellow-500" fill="currentColor" viewBox="0 0 24 24">
              <polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/>
            </svg>
            <span class="font-semibold text-black">{{ (episode.vote_average / 2).toFixed(1) }}/5</span>
            <span>{{ episode.vote_count.toLocaleString() }} ratings</span>
          </div>
        </div>
        <!-- Same rule as the episodes list: no watched toggle before it airs -->
        <div v-if="!isUpcoming" class="flex items-center gap-2 shrink-0">
          <span class="text-sm whitespace-nowrap">{{ isWatched ? 'Watched' : 'Not watched' }}</span>
          <button
            @click="toggleEpisode(selectedMedia.id, episode.season_number, episode.episode_number)"
            :aria-label="isWatched ? 'Mark as not watched' : 'Mark as watched'"
            :class="['w-8 h-8 rounded-full flex items-center justify-center', isWatched ? 'bg-green-500 text-white' : 'bg-gray-300 text-black']"
          >
            <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <polyline points="20 6 9 17 4 12" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
            </svg>
          </button>
        </div>
      </div>
      <p class="text-gray-700 border-b border-gray-200 pb-4">
        {{ episode.overview || 'No overview available.' }}
      </p>
      <div v-if="directors || writers" class="space-y-1 border-b border-gray-200 pb-4">
        <p v-if="directors"><span class="text-gray-500">Directed by </span><span class="font-semibold">{{ directors }}</span></p>
        <p v-if="writers"><span class="text-gray-500">Written by </span><span class="font-semibold">{{ writers }}</span></p>
      </div>
      <section v-if="episode.guest_stars?.length">
        <h2 class="text-gray-600 mb-3">Guest stars</h2>
        <PeopleRow :people="episode.guest_stars" />
      </section>
    </div>
  </div>
</template>
