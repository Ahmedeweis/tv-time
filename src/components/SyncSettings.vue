<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue';
import { invoke } from '@tauri-apps/api/core';

interface PeerInfo { id: string; name: string; addr: string; connected_at: string; last_sync: string | null }
interface KnownPeer { id: string; name: string; addr: string }
interface SyncStatus {
  enabled: boolean;
  device_id: string;
  device_name: string;
  code: string;
  port: number;
  peers: PeerInfo[];
  known_peers: KnownPeer[];
}

const status = ref<SyncStatus | null>(null);
const codeInput = ref('');
const manualAddr = ref('');
const message = ref<{ text: string; ok: boolean } | null>(null);
let timer: ReturnType<typeof setInterval> | null = null;

const refresh = async () => {
  try {
    status.value = await invoke<SyncStatus>('get_sync_status');
    if (!codeInput.value) codeInput.value = status.value.code;
  } catch (e) {
    console.error('Sync status failed:', e);
  }
};

const flash = (text: string, ok = true) => {
  message.value = { text, ok };
  setTimeout(() => { message.value = null; }, 3000);
};

const saveCode = async () => {
  try {
    status.value = await invoke<SyncStatus>('update_sync_settings', { code: codeInput.value });
    flash('Pairing code saved');
  } catch (e) {
    flash(String(e), false);
  }
};

const toggleEnabled = async () => {
  if (!status.value) return;
  try {
    status.value = await invoke<SyncStatus>('update_sync_settings', { enabled: !status.value.enabled });
  } catch (e) {
    flash(String(e), false);
  }
};

const connectManually = async () => {
  if (!manualAddr.value.trim()) return;
  try {
    await invoke('sync_connect', { addr: manualAddr.value.trim() });
    flash('Connecting…');
    setTimeout(refresh, 2000);
  } catch (e) {
    flash(String(e), false);
  }
};

onMounted(() => {
  refresh();
  timer = setInterval(refresh, 3000);
});
onUnmounted(() => {
  if (timer) clearInterval(timer);
});
</script>

<template>
  <section class="border border-gray-200 rounded-3xl p-6 bg-white shadow-sm">
    <div class="flex items-center gap-3 mb-4">
      <div class="w-10 h-10 rounded-full bg-green-50 flex items-center justify-center text-green-600">
        <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M8.111 16.404a5.5 5.5 0 017.778 0M12 20h.01m-7.08-7.071c3.904-3.905 10.236-3.905 14.141 0M1.394 9.393c5.857-5.857 15.355-5.857 21.213 0"/>
        </svg>
      </div>
      <div class="flex-1">
        <h2 class="text-xl font-bold text-gray-800">Wi-Fi Sync</h2>
        <p class="text-xs text-gray-500">Keep this device and your other device in sync on the same Wi-Fi</p>
      </div>
      <button
        v-if="status"
        @click="toggleEnabled"
        :class="['px-3 py-1.5 rounded-full text-sm font-semibold', status.enabled ? 'bg-green-600 text-white' : 'bg-gray-200 text-gray-600']"
      >
        {{ status.enabled ? 'On' : 'Off' }}
      </button>
    </div>

    <div v-if="status" class="space-y-4">
      <!-- Connection state -->
      <div v-if="status.peers.length" class="space-y-2">
        <div v-for="p in status.peers" :key="p.id" class="flex items-center gap-2 p-3 rounded-xl bg-green-50 border border-green-200">
          <span class="w-2.5 h-2.5 rounded-full bg-green-500"></span>
          <div class="flex-1 min-w-0">
            <p class="text-sm font-semibold text-green-900 truncate">Connected to {{ p.name }}</p>
            <p class="text-xs text-green-700">{{ p.addr }} · last sync {{ p.last_sync || 'just now' }}</p>
          </div>
        </div>
      </div>
      <div v-else class="flex items-center gap-2 p-3 rounded-xl bg-gray-50 border border-gray-200">
        <span class="w-2.5 h-2.5 rounded-full bg-gray-400"></span>
        <p class="text-sm text-gray-600">
          {{ status.enabled ? 'Looking for your other device… open the app there too.' : 'Sync is off.' }}
        </p>
      </div>

      <!-- Pairing code -->
      <div>
        <label class="block text-xs font-semibold text-gray-500 mb-1">Pairing code (must be the same on both devices)</label>
        <div class="flex gap-2">
          <input
            v-model="codeInput"
            inputmode="numeric"
            class="flex-1 min-w-0 px-3 py-2 border border-gray-300 rounded-xl text-lg tracking-widest font-mono"
          />
          <button @click="saveCode" class="px-4 py-2 rounded-xl bg-gray-900 text-white text-sm font-semibold">Save</button>
        </div>
      </div>

      <!-- Manual connect -->
      <div>
        <label class="block text-xs font-semibold text-gray-500 mb-1">Not finding it? Type the other device's IP</label>
        <div class="flex gap-2">
          <input
            v-model="manualAddr"
            placeholder="192.168.1.20"
            inputmode="decimal"
            class="flex-1 min-w-0 px-3 py-2 border border-gray-300 rounded-xl text-sm font-mono"
          />
          <button @click="connectManually" class="px-4 py-2 rounded-xl border border-gray-300 text-sm font-semibold">Connect</button>
        </div>
      </div>

      <p class="text-[11px] text-gray-400">This device: {{ status.device_name }}</p>
      <div
        v-if="message"
        :class="['p-2 rounded-xl text-center text-sm', message.ok ? 'bg-green-50 text-green-700' : 'bg-red-50 text-red-700']"
      >
        {{ message.text }}
      </div>
    </div>
  </section>
</template>
