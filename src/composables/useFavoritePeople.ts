import { ref, computed } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { newCredits, allCreditKeys } from '../personCredits';

// The favorite actors list (see ActorsView.vue).
// State lives at module level so the search and scroll survive opening an actor and coming back
// (pages are remounted on every navigation).
export interface FavoritePerson {
  id: number;
  name: string;
  profile_path: string | null;
  added_at: string;
  reviewed_at: string | null;
  reviewed_keys: string[];
}

const people = ref<FavoritePerson[]>([]);
const loaded = ref(false);
const ids = computed(() => new Set(people.value.map((p) => p.id)));
const byId = computed(() => new Map(people.value.map((p) => [p.id, p])));

// How many titles each reviewed actor got since the review (filled by checkUpdates)
const newCounts = ref<Record<number, number>>({});
const checkedAt: Record<number, number> = {};
const CHECK_EVERY_MS = 30 * 60 * 1000;
const setNewCount = (personId: number, count: number) => {
  checkedAt[personId] = Date.now();
  if (newCounts.value[personId] !== count) newCounts.value = { ...newCounts.value, [personId]: count };
};
const totalWithNew = computed(() =>
  people.value.filter((p) => p.reviewed_at && (newCounts.value[p.id] ?? 0) > 0).length
);

// Ask TMDB for each reviewed actor's titles (4 at a time, each at most every 30 minutes)
let checking = false;
async function checkUpdates() {
  if (checking) return;
  checking = true;
  try {
    const due = people.value.filter(
      (p) => p.reviewed_at && Date.now() - (checkedAt[p.id] ?? 0) > CHECK_EVERY_MS
    );
    let next = 0;
    const worker = async () => {
      while (next < due.length) {
        const p = due[next++];
        try {
          const data = await invoke<any>('get_person_details', { personId: p.id });
          setNewCount(p.id, newCredits(data, p.reviewed_keys).length);
        } catch (e) {
          console.error('Check actor updates failed:', p.name, e);
        }
      }
    };
    await Promise.all([worker(), worker(), worker(), worker()]);
  } finally {
    checking = false;
  }
}

async function markReviewed(person: { id: number; name: string; profile_path?: string | null }, keys: string[]) {
  try {
    await invoke('mark_person_reviewed', {
      personId: person.id,
      name: person.name,
      profilePath: person.profile_path ?? null,
      keys,
    });
    setNewCount(person.id, 0);
    await load();
  } catch (e) {
    console.error('Mark actor reviewed failed:', e);
  }
}

// Mark reviewed without opening the actor page (fetches their titles first)
const reviewing = ref<Set<number>>(new Set());
async function markReviewedFromList(person: { id: number; name: string; profile_path?: string | null }) {
  if (reviewing.value.has(person.id)) return;
  reviewing.value = new Set(reviewing.value).add(person.id);
  try {
    const data = await invoke<any>('get_person_details', { personId: person.id });
    await markReviewed(person, allCreditKeys(data));
  } catch (e) {
    console.error('Mark actor reviewed failed:', e);
  } finally {
    const next = new Set(reviewing.value);
    next.delete(person.id);
    reviewing.value = next;
  }
}

async function clearReview(personId: number) {
  try {
    await invoke('clear_person_review', { personId });
    await load();
  } catch (e) {
    console.error('Clear actor review failed:', e);
  }
}

const query = ref('');
const results = ref<any[]>([]);
const searching = ref(false);
const searchFailed = ref(false);
let searchId = 0;

let scrollTop = 0;
let listening = false;

async function load() {
  try {
    people.value = await invoke<FavoritePerson[]>('get_favorite_people');
  } catch (e) {
    console.error('Load favorite people failed:', e);
  } finally {
    loaded.value = true;
  }
}

async function add(person: { id: number; name: string; profile_path?: string | null }) {
  if (ids.value.has(person.id)) return;
  try {
    await invoke('add_favorite_person', {
      personId: person.id,
      name: person.name,
      profilePath: person.profile_path ?? null,
    });
    await load();
  } catch (e) {
    console.error('Add favorite person failed:', e);
  }
}

async function remove(personId: number) {
  try {
    await invoke('remove_favorite_person', { personId });
    people.value = people.value.filter((p) => p.id !== personId);
  } catch (e) {
    console.error('Remove favorite person failed:', e);
  }
}

// Removing always asks first (RemoveActorConfirm.vue shows the dialog)
type PersonRef = { id: number; name: string; profile_path?: string | null };
const pendingRemoval = ref<PersonRef | null>(null);
const askRemove = (person: PersonRef) => {
  pendingRemoval.value = { id: person.id, name: person.name, profile_path: person.profile_path ?? null };
};
const confirmRemove = async () => {
  const person = pendingRemoval.value;
  pendingRemoval.value = null;
  if (person) await remove(person.id);
};
const cancelRemove = () => {
  pendingRemoval.value = null;
};

const toggle = (person: PersonRef) =>
  ids.value.has(person.id) ? askRemove(person) : add(person);

// TMDB people search, keeping actors only
async function search(text: string) {
  const q = text.trim();
  const id = ++searchId;
  searchFailed.value = false;
  if (!q) {
    results.value = [];
    searching.value = false;
    return;
  }
  searching.value = true;
  try {
    const data = await invoke<any>('search_people', { query: q });
    if (id !== searchId) return; // a newer search is on its way
    results.value = (data?.results ?? []).filter((p: any) => p.known_for_department === 'Acting');
  } catch (e) {
    console.error('Search people failed:', e);
    if (id === searchId) {
      results.value = [];
      searchFailed.value = true;
    }
  } finally {
    if (id === searchId) searching.value = false;
  }
}

// Opening the page fresh (from Lists) starts with an empty search at the top
function reset() {
  searchId++;
  query.value = '';
  results.value = [];
  searching.value = false;
  searchFailed.value = false;
  scrollTop = 0;
}

export function useFavoritePeople() {
  if (!listening) {
    listening = true;
    // Another device may have changed the list over Wi-Fi sync
    listen('sync-applied', () => load()).catch((e) => console.error('Sync listener unavailable:', e));
  }
  return {
    people,
    loaded,
    ids,
    byId,
    newCounts,
    totalWithNew,
    setNewCount,
    checkUpdates,
    markReviewed,
    markReviewedFromList,
    reviewing,
    clearReview,
    query,
    results,
    searching,
    searchFailed,
    load,
    add,
    remove,
    toggle,
    pendingRemoval,
    askRemove,
    confirmRemove,
    cancelRemove,
    search,
    reset,
    getScroll: () => scrollTop,
    saveScroll: (top: number) => { scrollTop = top; },
  };
}
