<script setup lang="ts">
// Checks GitHub Releases for a newer version.
// mode="banner": silent check on startup, shows a strip only when an update exists.
// mode="card":   Profile section with a manual "Check for updates" button.
import { ref, onMounted } from 'vue';
import { invoke } from '@tauri-apps/api/core';

interface UpdateInfo {
  current_version: string;
  latest_version: string;
  has_update: boolean;
  download_url: string;
  notes: string;
}

const props = withDefaults(defineProps<{ mode?: 'banner' | 'card' }>(), { mode: 'card' });

const info = ref<UpdateInfo | null>(null);
const checking = ref(false);
const error = ref('');
const dismissed = ref(false);

const check = async () => {
  checking.value = true;
  error.value = '';
  try {
    info.value = await invoke<UpdateInfo>('check_for_update');
  } catch (e) {
    error.value = String(e);
  } finally {
    checking.value = false;
  }
};

const download = async () => {
  if (!info.value) return;
  try {
    await invoke('open_update_download', { url: info.value.download_url });
  } catch (e) {
    error.value = String(e);
  }
};

onMounted(() => {
  if (props.mode === 'banner') {
    // Only nag once per app launch, and never block startup.
    setTimeout(check, 3000);
  }
});
</script>

<template>
  <!-- Startup banner -->
  <div
    v-if="mode === 'banner' && info?.has_update && !dismissed"
    class="fixed top-0 inset-x-0 z-[70] bg-blue-600 text-white px-4 py-3 flex items-center gap-3 shadow-lg"
    style="padding-top: calc(env(safe-area-inset-top, 0px) + 0.75rem);"
  >
    <span class="flex-1 text-sm font-semibold">
      New version {{ info.latest_version }} is available
    </span>
    <button class="bg-white text-blue-700 font-bold text-sm px-4 py-1.5 rounded-full cursor-pointer" @click="download">
      Update
    </button>
    <button class="text-white/80 text-xl leading-none px-1 cursor-pointer" aria-label="Dismiss" @click="dismissed = true">
      &times;
    </button>
  </div>

  <!-- Profile card -->
  <section v-else-if="mode === 'card'" class="border border-gray-200 rounded-3xl p-6 bg-white shadow-sm">
    <div class="flex items-center gap-3 mb-4">
      <div class="w-10 h-10 rounded-full bg-green-50 flex items-center justify-center text-green-600">
        <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15"/>
        </svg>
      </div>
      <div class="flex-1">
        <h2 class="text-xl font-bold text-gray-800">App Updates</h2>
        <p class="text-xs text-gray-500">
          <template v-if="info">Installed: v{{ info.current_version }} · Latest: v{{ info.latest_version }}</template>
          <template v-else>Get the newest version from GitHub</template>
        </p>
      </div>
    </div>

    <button
      v-if="info?.has_update"
      type="button"
      class="w-full bg-blue-600 hover:bg-blue-700 text-white font-semibold py-3 rounded-2xl cursor-pointer"
      @click="download"
    >
      Download v{{ info.latest_version }}
    </button>
    <button
      v-else
      type="button"
      class="w-full border border-gray-200 hover:bg-gray-50 text-gray-800 font-semibold py-3 rounded-2xl cursor-pointer disabled:opacity-60"
      :disabled="checking"
      @click="check"
    >
      {{ checking ? 'Checking…' : 'Check for updates' }}
    </button>

    <p v-if="info && !info.has_update && !checking" class="mt-3 text-center text-sm text-green-700 font-semibold">
      You're on the latest version
    </p>
    <p v-if="info?.has_update && info.notes" class="mt-3 text-xs text-gray-600 whitespace-pre-line">{{ info.notes }}</p>
    <p v-if="error" class="mt-3 text-center text-sm text-red-600">{{ error }}</p>
  </section>
</template>
