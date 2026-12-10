<script setup lang="ts">
import { ref, computed, watch, onMounted, onBeforeUnmount } from 'vue';
import { useAppState } from '../composables/useAppState';

// The selected movies as a poster grid, with a button that saves it all as one PNG image
const emit = defineEmits<{ close: [] }>();
const { selectedMovies, removeSelectedMovie, invoke, TMDB_IMG } = useAppState();

const posters = ref<Record<number, string | null>>({});
const loading = ref(true);
const saving = ref(false);
const status = ref('');

const loadPosters = async () => {
  const missing = selectedMovies.value.map((m) => m.mediaId).filter((id) => !(id in posters.value));
  if (!missing.length) {
    loading.value = false;
    return;
  }
  try {
    const found = (await invoke('get_movie_posters', { mediaIds: missing })) as Record<string, string | null>;
    const next = { ...posters.value };
    for (const id of missing) next[id] = found[String(id)] ?? null;
    posters.value = next;
  } catch (e) {
    console.error('Load posters failed:', e);
  } finally {
    loading.value = false;
  }
};
onMounted(loadPosters);
watch(() => selectedMovies.value.length, (count) => {
  if (count === 0) emit('close');
});

const items = computed(() =>
  selectedMovies.value.map((m) => ({ ...m, poster: posters.value[m.mediaId] ?? null }))
);

// --- Image: just the posters in a grid on a dark background --- //
const POSTER_W = 300;
const POSTER_H = 450;
const GAP = 28;
const PAD = 48;

const loadImage = (src: string) =>
  new Promise<HTMLImageElement | null>((resolve) => {
    const img = new Image();
    img.crossOrigin = 'anonymous'; // the tmdbimg protocol sends CORS headers, keeping the canvas exportable
    img.onload = () => resolve(img);
    img.onerror = () => resolve(null);
    img.src = src;
  });

const roundRect = (ctx: CanvasRenderingContext2D, x: number, y: number, w: number, h: number, r: number) => {
  ctx.beginPath();
  ctx.moveTo(x + r, y);
  ctx.arcTo(x + w, y, x + w, y + h, r);
  ctx.arcTo(x + w, y + h, x, y + h, r);
  ctx.arcTo(x, y + h, x, y, r);
  ctx.arcTo(x, y, x + w, y, r);
  ctx.closePath();
};

const saveImage = async () => {
  const list = items.value;
  if (!list.length || saving.value) return;
  saving.value = true;
  status.value = '';
  try {
    const cols = Math.min(list.length, 5);
    const rows = Math.ceil(list.length / cols);
    const canvas = document.createElement('canvas');
    canvas.width = PAD * 2 + cols * POSTER_W + (cols - 1) * GAP;
    canvas.height = PAD * 2 + rows * POSTER_H + (rows - 1) * GAP;
    const ctx = canvas.getContext('2d')!;
    ctx.fillStyle = '#111111';
    ctx.fillRect(0, 0, canvas.width, canvas.height);

    const images = await Promise.all(list.map((m) => (m.poster ? loadImage(`${TMDB_IMG}w342${m.poster}`) : Promise.resolve(null))));
    list.forEach((_movie, i) => {
      const x = PAD + (i % cols) * (POSTER_W + GAP);
      const y = PAD + Math.floor(i / cols) * (POSTER_H + GAP);
      ctx.save();
      roundRect(ctx, x, y, POSTER_W, POSTER_H, 14);
      ctx.clip();
      const img = images[i];
      if (img) {
        ctx.drawImage(img, x, y, POSTER_W, POSTER_H);
      } else {
        ctx.fillStyle = '#2a2a2a';
        ctx.fillRect(x, y, POSTER_W, POSTER_H);
      }
      ctx.restore();
    });

    const dataBase64 = canvas.toDataURL('image/png').split(',')[1];
    await invoke('save_image_file', { defaultName: 'selected-movies.png', dataBase64 });
    status.value = 'Image saved';
  } catch (error: any) {
    if (error !== 'Save cancelled by user') status.value = `Save failed: ${error?.message ?? error}`;
  } finally {
    saving.value = false;
  }
};

// --- Each poster on its own: big preview, single download, or all into a folder --- //
type Item = (typeof items.value)[number];
const preview = ref<Item | null>(null);
const fileName = (m: Item) => (m.year ? `${m.title} (${m.year})` : m.title);

const savePoster = async (movie: Item) => {
  if (!movie.poster) return;
  status.value = '';
  try {
    await invoke('save_poster', { posterPath: movie.poster, name: fileName(movie) });
    status.value = 'Poster saved';
  } catch (error: any) {
    if (error !== 'Save cancelled by user') status.value = `Save failed: ${error}`;
  }
};

const saveEach = async () => {
  const list = items.value.filter((m) => m.poster);
  if (!list.length || saving.value) return;
  saving.value = true;
  status.value = '';
  try {
    const count = (await invoke('save_posters_to_folder', {
      posters: list.map((m) => ({ poster_path: m.poster, name: fileName(m) })),
    })) as number;
    status.value = `Saved ${count} ${count === 1 ? 'poster' : 'posters'}`;
  } catch (error: any) {
    if (error !== 'Save cancelled by user') status.value = `Save failed: ${error}`;
  } finally {
    saving.value = false;
  }
};

// Esc closes the preview first, then the page (captured first so the app does not also go back a page)
const onKey = (e: KeyboardEvent) => {
  if (e.key !== 'Escape') return;
  e.preventDefault();
  e.stopPropagation();
  if (preview.value) preview.value = null;
  else emit('close');
};
onMounted(() => window.addEventListener('keydown', onKey, true));
onBeforeUnmount(() => window.removeEventListener('keydown', onKey, true));
</script>
<template>
  <div class="fixed inset-0 z-[65] bg-black/60 flex items-center justify-center p-4" @click.self="emit('close')">
    <div class="bg-white rounded-2xl shadow-2xl w-full max-w-6xl max-h-[90vh] flex flex-col overflow-hidden" role="dialog" aria-modal="true">
      <div class="flex flex-wrap items-center gap-3 px-5 py-4 border-b border-gray-200">
        <div class="flex-1 min-w-0">
          <h2 class="text-xl font-bold">Selected movies</h2>
          <p class="text-xs text-gray-500">{{ items.length }} {{ items.length === 1 ? 'movie' : 'movies' }}</p>
        </div>
        <span v-if="status" class="text-sm font-semibold" :class="status.startsWith('Save failed') ? 'text-red-600' : 'text-green-600'">{{ status }}</span>
        <button
          @click="saveEach"
          :disabled="saving || loading"
          class="inline-flex items-center gap-2 px-4 py-2 rounded-full text-sm font-semibold bg-gray-100 hover:bg-gray-200 disabled:opacity-60 text-gray-800"
          title="Save every poster as its own file in a folder"
        >
          <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M3 7a2 2 0 012-2h4l2 2h8a2 2 0 012 2v8a2 2 0 01-2 2H5a2 2 0 01-2-2V7z"/>
          </svg>
          Save each
        </button>
        <button
          @click="saveImage"
          :disabled="saving || loading"
          class="inline-flex items-center gap-2 px-4 py-2 rounded-full text-sm font-semibold bg-yellow-400 hover:bg-yellow-500 disabled:opacity-60 text-black"
        >
          <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 16v2a2 2 0 002 2h12a2 2 0 002-2v-2M7 10l5 5 5-5M12 15V3"/>
          </svg>
          {{ saving ? 'Saving…' : 'Save image' }}
        </button>
        <button @click="emit('close')" aria-label="Close" class="p-2 rounded-full text-gray-500 hover:bg-gray-100">
          <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12"/>
          </svg>
        </button>
      </div>
      <div class="overflow-y-auto p-5">
        <div class="grid grid-cols-3 sm:grid-cols-4 md:grid-cols-5 gap-4">
          <div v-for="movie in items" :key="movie.mediaId" class="group" :title="movie.year ? `${movie.title} (${movie.year})` : movie.title">
            <div class="relative">
              <img
                v-if="movie.poster"
                :src="`${TMDB_IMG}w342${movie.poster}`"
                :alt="movie.title"
                class="w-full aspect-[2/3] object-cover rounded-lg bg-gray-200 cursor-zoom-in"
                @click="preview = movie"
              />
              <button
                v-if="movie.poster"
                @click="savePoster(movie)"
                :aria-label="`Download ${movie.title} poster`"
                title="Download this poster"
                class="absolute top-1 left-1 w-7 h-7 flex items-center justify-center rounded-full bg-black/60 hover:bg-yellow-400 hover:text-black text-white shadow transition opacity-0 group-hover:opacity-100 focus:opacity-100"
              >
                <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M4 16v2a2 2 0 002 2h12a2 2 0 002-2v-2M7 10l5 5 5-5M12 15V3"/>
                </svg>
              </button>
              <div v-else class="w-full aspect-[2/3] rounded-lg bg-gray-200" :class="{ 'animate-pulse': loading }" />
              <button
                @click="removeSelectedMovie(movie.mediaId)"
                :aria-label="`Remove ${movie.title}`"
                class="absolute top-1 right-1 w-6 h-6 flex items-center justify-center rounded-full bg-black/60 hover:bg-red-600 text-white shadow transition opacity-0 group-hover:opacity-100 focus:opacity-100"
              >
                <svg class="w-3.5 h-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M6 18L18 6M6 6l12 12"/>
                </svg>
              </button>
            </div>
          </div>
        </div>
      </div>
    </div>
    <!-- One poster, big -->
    <div
      v-if="preview && preview.poster"
      class="fixed inset-0 z-[66] bg-black/85 flex flex-col items-center justify-center gap-4 p-6"
      @click.self="preview = null"
    >
      <img
        :src="`${TMDB_IMG}w780${preview.poster}`"
        :alt="preview.title"
        class="max-h-[80vh] max-w-full object-contain rounded-lg shadow-2xl"
      />
      <div class="flex items-center gap-3">
        <button
          @click="savePoster(preview)"
          class="inline-flex items-center gap-2 px-5 py-2 rounded-full text-sm font-semibold bg-yellow-400 hover:bg-yellow-500 text-black"
        >
          <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 16v2a2 2 0 002 2h12a2 2 0 002-2v-2M7 10l5 5 5-5M12 15V3"/>
          </svg>
          Download
        </button>
        <button @click="preview = null" class="px-5 py-2 rounded-full text-sm font-semibold bg-white/10 hover:bg-white/20 text-white">Close</button>
      </div>
      <span v-if="status" class="text-sm font-semibold" :class="status.startsWith('Save failed') ? 'text-red-400' : 'text-green-400'">{{ status }}</span>
    </div>
  </div>
</template>
