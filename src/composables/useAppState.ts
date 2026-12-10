import { ref, onMounted, onUnmounted, computed, nextTick, watch, provide, inject, type InjectionKey } from 'vue';
import { useRoute } from 'vue-router';
import moviesIcon from '../assets/movies.png';
import { TMDB_IMG } from '../tmdbImage';
import { invoke as tauriInvoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';

// All app state and logic (moved as-is from App.vue).
// Created once in App.vue via provideAppState(); views read it with useAppState().
function createAppState() {
  const isTauri = true;
  // Wrapper for invoke (direct call to Tauri)
  const invoke = async (cmd: string, args?: any) => {
    console.log(`[App.vue] Calling ${cmd} with args:`, args);
    try {
      const result = await tauriInvoke(cmd, args);
      console.log(`[App.vue] ${cmd} returned:`, result);
      return result;
    } catch (error) {
      console.error(`[App.vue] ${cmd} failed:`, error);
      throw error;
    }
  };
  // Logo SVG
  const logoSvg = `<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 100 100'><rect width='100' height='100' rx='16' fill='#545454'/><rect x='20' y='20' width='20' height='20' fill='#fdeb69'/><rect x='40' y='20' width='20' height='20' fill='#fce45e'/><rect x='60' y='20' width='20' height='20' fill='#f3d457'/><rect x='40' y='40' width='20' height='20' fill='#f9d457'/><rect x='40' y='60' width='20' height='20' fill='#efbe4e'/></svg>`;
  const logoUrl = `data:image/svg+xml;utf8,${encodeURIComponent(logoSvg)}`;
  // TMDB Auth & Account state
  const tmdbSessionId = ref<string | null>(null);
  const tmdbAccount = ref<any | null>(null);
  const isAuthenticating = ref(false);
  const pendingRequestToken = ref<string | null>(null);
  // Page state for bottom nav
  const currentPage = ref('home');
  const activeTab = ref('unwatched');
  const route = useRoute();
  const selectedMedia = ref<any>(null);
  interface MediaCache {
    media_id: number;
    title: string;
    poster_path: string | null;
    media_type: string;
    release_date: string | null;
    synopsis_cached_json_data: string;
  }
  interface UserWatchlistItem {
    media_id: number;
    status: string;
    last_watched_date: string | null;
    notes: string | null;
    watched_episode_count?: number;
  }
  interface WatchlistDashboard {
    released_watchlist: [MediaCache, UserWatchlistItem][];
    upcoming_watchlist: [MediaCache, UserWatchlistItem][];
  }
  const searchQuery = ref('');
  const searchResults = ref<any[]>([]);
  const searchFilter = ref<'all' | 'movie' | 'tv'>('all');
  const searchResultsMovies = computed(() =>
    searchResults.value.filter((item) => (item.media_type || (item.title ? 'movie' : 'tv')) === 'movie')
  );
  const searchResultsTv = computed(() =>
    searchResults.value.filter((item) => (item.media_type || (item.title ? 'movie' : 'tv')) === 'tv')
  );
  const setSearchFilter = (filter: 'all' | 'movie' | 'tv') => {
    searchFilter.value = filter;
  };
  const releasedWatchlist = ref<[MediaCache, UserWatchlistItem][]>([]);
  const upcomingWatchlist = ref<[MediaCache, UserWatchlistItem][]>([]);
  const loading = ref(false);
  const showTrailerModal = ref(false);
  const trailerKey = ref<string | null>(null);
  const tvSeasons = ref<any[]>([]);
  const watchedEpisodes = ref<Set<string>>(new Set());
  const similarMedia = ref<any[]>([]);
  const similarScrollRef = ref<HTMLElement | null>(null);
  const watchedSectionRef = ref<HTMLElement | null>(null);
  const jumpToWatched = () => {
    if (!watchedSectionRef.value) return;
    watchedSectionRef.value.scrollIntoView({ behavior: 'smooth', block: 'start' });
  };
  const mediaHistory = ref<any[]>([]); // Track history for back button navigation
  const detailsReturnPage = ref('home'); // Page that opened the details page (Back returns there)
  const scrollPositions = ref<Record<string, number>>({}); // Store scroll positions for each page
  const homePageContainerRef = ref<HTMLElement | null>(null); // Ref for home page scroll container
  const profilePageContainerRef = ref<HTMLElement | null>(null); // Ref for profile page scroll container
  const showsPageContainerRef = ref<HTMLElement | null>(null); // Ref for shows page scroll container
  const listsPageContainerRef = ref<HTMLElement | null>(null); // Ref for lists page scroll container
  const listViewPageContainerRef = ref<HTMLElement | null>(null); // Ref for list view page scroll container
  const discoverPageContainerRef = ref<HTMLElement | null>(null); // Ref for discover page scroll container
  const collectionPageContainerRef = ref<HTMLElement | null>(null); // Ref for profile "All" collection page scroll container
  const personPageContainerRef = ref<HTMLElement | null>(null); // Ref for actor page scroll container
  const activeDetailsTab = ref<'about' | 'more' | 'episodes'>('about');
  const activeShowsTab = ref<'watchlist' | 'upcoming'>('watchlist');
  const trailerVideo = ref<any>(null);
  const expandedSeason = ref<number | null>(null);
  const seasonEpisodes = ref<any[]>([]);
  const upcomingEpisodes = ref<any[]>([]);
  const nextEpisodesToWatch = ref<any[]>([]);
  const isLoadingNextEpisodes = ref(true);
  const favoriteMediaIds = ref<Set<number>>(new Set());
  const favoriteItems = ref<FavoriteItem[]>([]);
  const downloadedMovies = ref<MediaCache[]>([]);
  const downloadedMovieIds = computed(() => new Set(downloadedMovies.value.map(media => media.media_id)));
  interface FavoriteItem {
    media_id: number;
    title: string;
    poster_path: string | null;
    media_type: string;
    release_date: string | null;
    added_at: string;
  }
  // Lists state
  interface UserList {
    list_id: number;
    name: string;
    created_at: string;
    updated_at: string;
    item_count: number;
    genre?: string | null;
  }
  interface ListItem {
    media_id: number;
    title: string;
    poster_path: string | null;
    media_type: string;
    release_date: string | null;
    added_at: string;
  }
  interface StatsData {
    total_watchlist_movies: number;
    total_watchlist_shows: number;
    total_watched_movies: number;
    total_watched_episodes: number;
    total_watch_time_minutes: number;
    total_movie_watch_time_minutes: number;
    total_tv_watch_time_minutes: number;
  }
  const formatWatchDuration = (totalMinutes: number): string => {
    if (totalMinutes <= 0) return '0 m';
    const minsPerHour = 60;
    const minsPerDay = 24 * minsPerHour;
    const minsPerMonth = 30 * minsPerDay;
    const months = Math.floor(totalMinutes / minsPerMonth);
    let remaining = totalMinutes - (months * minsPerMonth);
    const days = Math.floor(remaining / minsPerDay);
    remaining = remaining - (days * minsPerDay);
    const hours = Math.floor(remaining / minsPerHour);
    const minutes = remaining - (hours * minsPerHour);
    const parts: string[] = [];
    if (months > 0) parts.push(`${months} mo`);
    if (days > 0) parts.push(`${days} d`);
    if (hours > 0) parts.push(`${hours} h`);
    if (minutes > 0) parts.push(`${minutes} m`);
    return parts.join(' • ');
  };
  // Helper to get structured time breakdown (months, days, hours)
  const getTimeBreakdown = (totalMinutes: number): { months: number; days: number; hours: number } => {
    if (totalMinutes <= 0) return { months: 0, days: 0, hours: 0 };
    const minsPerHour = 60;
    const minsPerDay = 24 * minsPerHour;
    const minsPerMonth = 30 * minsPerDay;
    const months = Math.floor(totalMinutes / minsPerMonth);
    let remaining = totalMinutes - (months * minsPerMonth);
    const days = Math.floor(remaining / minsPerDay);
    remaining = remaining - (days * minsPerDay);
    const hours = Math.floor(remaining / minsPerHour);
    return { months, days, hours };
  };
  // Format number with K suffix (e.g., 1500 -> 1.5K)
  const formatNumberShort = (num: number): string => {
    if (num >= 1000) {
      return (num / 1000).toFixed(1).replace(/\.0$/, '') + 'K';
    }
    return num.toString();
  };
  // Format number with commas for exact count (e.g., 1650 -> 1,650)
  const formatNumberExact = (num: number): string => {
    return num.toLocaleString('en-US');
  };
  const userLists = ref<UserList[]>([]);
  const selectedList = ref<UserList | null>(null);
  const selectedListItems = ref<ListItem[]>([]);
  const listPreviewItems = ref<Record<number, ListItem[]>>({});
  const currentMediaInListIds = ref<Set<number>>(new Set());
  const refreshCurrentMediaListMembership = async () => {
    if (!selectedMedia.value) {
      currentMediaInListIds.value = new Set();
      return;
    }
    const mediaId = selectedMedia.value.id;
    const inLists = new Set<number>();
    await Promise.all(userLists.value.map(async (list) => {
      try {
        const items: ListItem[] = await invoke('get_list_items', { listId: list.list_id });
        if (items.some(item => item.media_id === mediaId)) {
          inLists.add(list.list_id);
        }
      } catch (e) {
        // ignore
      }
    }));
    // Also check currently opened list
    if (selectedList.value?.list_id !== undefined && selectedListItems.value.some(i => i.media_id === mediaId)) {
      inLists.add(selectedList.value.list_id);
    }
    currentMediaInListIds.value = inLists;
  };
  const openAddToListModal = async () => {
    showAddToListModal.value = true;
    // Ensure we have fresh lists loaded
    if (userLists.value.length === 0) {
      try { await loadLists(); } catch {}
    }
    // Now check membership fully (ignore preview slice)
    await refreshCurrentMediaListMembership();
  };
  const showCreateListModal = ref(false);
  const showRenameListModal = ref(false);
  const showDeleteListConfirm = ref(false);
  const showAddToListModal = ref(false);
  const showImportConfirm = ref(false);
  const backupStatus = ref<{ type: 'success' | 'error' | ''; message: string }>({ type: '', message: '' });
  const isExporting = ref(false);
  const isImporting = ref(false);
  const showScrollToTop = ref(false);
  const SCROLL_TO_TOP_THRESHOLD = 300;
  const getActiveScrollContainer = (): HTMLElement | null => {
    switch (currentPage.value) {
      case 'home':
        return homePageContainerRef.value;
      case 'profile':
        return profilePageContainerRef.value;
      case 'shows':
        return showsPageContainerRef.value;
      case 'lists':
        return listsPageContainerRef.value;
      case 'list-view':
        return listViewPageContainerRef.value;
      case 'discover':
        return discoverPageContainerRef.value;
      case 'collection':
        return collectionPageContainerRef.value;
      case 'person':
        return personPageContainerRef.value;
      case 'details':
        return document.documentElement || document.body;
      default:
        return document.documentElement || document.body;
    }
  };
  const updateScrollToTopVisibility = () => {
    const container = getActiveScrollContainer();
    if (!container) {
      showScrollToTop.value = false;
      return;
    }
    const top = currentPage.value === 'details'
      ? window.scrollY || document.documentElement.scrollTop || document.body.scrollTop
      : container.scrollTop;
    showScrollToTop.value = top > SCROLL_TO_TOP_THRESHOLD;
  };
  const scrollToTop = () => {
    const container = getActiveScrollContainer();
    if (!container) return;
    if (currentPage.value === 'details') {
      window.scrollTo({ top: 0, behavior: 'smooth' });
    } else {
      container.scrollTo({ top: 0, behavior: 'smooth' });
    }
  };
  const activeScrollListeners = new Map<HTMLElement, EventListener>();
  const attachScrollListeners = () => {
    const containers = [
      homePageContainerRef,
      profilePageContainerRef,
      showsPageContainerRef,
      listsPageContainerRef,
      listViewPageContainerRef,
      discoverPageContainerRef,
      collectionPageContainerRef,
      personPageContainerRef,
    ];
    containers.forEach((refObj) => {
      const el = refObj.value;
      if (el && !activeScrollListeners.has(el)) {
        const handler: EventListener = () => updateScrollToTopVisibility();
        el.addEventListener('scroll', handler, { passive: true });
        activeScrollListeners.set(el, handler);
      }
    });
    if (!activeScrollListeners.has(window as any)) {
      const handler: EventListener = () => updateScrollToTopVisibility();
      window.addEventListener('scroll', handler, { passive: true });
      activeScrollListeners.set(window as any, handler);
    }
  };
  const detachScrollListeners = () => {
    activeScrollListeners.forEach((handler, el) => {
      el.removeEventListener('scroll', handler);
    });
    activeScrollListeners.clear();
  };
  const newListName = ref('');
  const renameListName = ref('');
  const listToRename = ref<UserList | null>(null);
  const listToDelete = ref<UserList | null>(null);
  const currentListPage = ref<'lists' | 'view'>('lists');
  // Profile "All" page: which profile row is opened in full
  type ProfileCollection = 'shows' | 'favorite-shows' | 'movies' | 'favorite-movies' | 'downloaded';
  const selectedCollection = ref<ProfileCollection | null>(null);
  const openCollection = (collection: ProfileCollection) => {
    selectedCollection.value = collection;
    delete scrollPositions.value['collection']; // a freshly opened "All" page starts at the top
    navigateToPage('collection');
  };
  const stats = ref<StatsData | null>(null);
  const loadStats = async () => {
    try {
      const statsData = await invoke<StatsData>('get_stats');
      stats.value = statsData;
    } catch (error) {
      console.error('Load stats error:', error);
    }
  };
  const favoriteShows = computed(() => favoriteItems.value.filter(item => item.media_type === 'tv'));
  const favoriteMovies = computed(() => favoriteItems.value.filter(item => item.media_type === 'movie'));
  const watchlistMediaIds = computed(() => {
    const ids = new Set<number>();
    releasedWatchlist.value.forEach(([media]) => ids.add(media.media_id));
    upcomingWatchlist.value.forEach(([media]) => ids.add(media.media_id));
    return ids;
  });
  const watchedReleased = computed(() => releasedWatchlist.value.filter(m => m[1].status === 'watched' && m[0].media_type !== 'tv'));
  const unwatchedReleased = computed(() => releasedWatchlist.value.filter(m => m[1].status === 'to_watch' && m[0].media_type !== 'tv'));
  // Helper to sort and smart group movies by ranges
  const groupMoviesBySmartRanges = (movies: [MediaCache, UserWatchlistItem][]) => {
    // Step 1: Separate known and unknown release dates
    const known = [];
    const unknown = [];
    for (const movie of movies) {
      if (movie[0].release_date) {
        known.push(movie);
      } else {
        unknown.push(movie);
      }
    }
    // Step 2: Sort known movies descending
    const sortedKnown = [...known].sort((a, b) => {
      const dateA = new Date(a[0].release_date!).getTime();
      const dateB = new Date(b[0].release_date!).getTime();
      return dateB - dateA;
    });
    // Step3: Group known by year first
    const yearGroups = new Map<number, [MediaCache, UserWatchlistItem][]>();
    for (const movie of sortedKnown) {
      const year = new Date(movie[0].release_date!).getFullYear();
      if (!yearGroups.has(year)) {
        yearGroups.set(year, []);
      }
      yearGroups.get(year)!.push(movie);
    }
    // Step4: Sort years descending
    const sortedYears = Array.from(yearGroups.keys()).sort((a, b) => b - a);
    // Step5: Create buckets (smart grouping)
    const buckets: Array<{label: string, movies: [MediaCache, UserWatchlistItem][]}> = [];
    let currentBucket: {minYear: number, maxYear: number, movies: [MediaCache, UserWatchlistItem][]} | null = null;
    const MIN_BUCKET_SIZE = 5; // Minimum number of movies per bucket (except last)
    for (const year of sortedYears) {
      const moviesInYear = yearGroups.get(year)!;
      const yearCount = moviesInYear.length;
      if (yearCount > 4) {
        // If current bucket exists, close it first!
        if (currentBucket) {
          buckets.push({
            label: `${currentBucket.maxYear} - ${currentBucket.minYear}`,
            movies: currentBucket.movies
          });
          currentBucket = null;
        }
        // Add standalone year bucket!
        buckets.push({label: year.toString(), movies: moviesInYear});
      } else {
        // Add to current bucket or create new!
        if (!currentBucket) {
          currentBucket = {
            minYear: year,
            maxYear: year,
            movies: [...moviesInYear]
          };
        } else {
          // Check if adding would exceed or hit min size
          const newCount = currentBucket.movies.length + yearCount;
          if (newCount >= MIN_BUCKET_SIZE) {
            // Close current bucket!
            buckets.push({
              label: `${currentBucket.maxYear} - ${year}`,
              movies: [...currentBucket.movies, ...moviesInYear]
            });
            currentBucket = null;
          } else {
            // Add to current!
            currentBucket.minYear = year;
            currentBucket.movies.push(...moviesInYear);
          }
        }
      }
    }
    // Add any remaining movies in current bucket!
    if (currentBucket) {
      buckets.push({
        label: `${currentBucket.maxYear} - ${currentBucket.minYear}`,
        movies: currentBucket.movies
      });
    }
    // Finally add Unknown if any!
    if (unknown.length > 0) {
      buckets.push({label: 'Unknown', movies: unknown});
    }
    return buckets;
  };
  // Grouped and sorted movies for UI
  const groupedWatchedMovies = computed(() => groupMoviesBySmartRanges(watchedReleased.value));
  const groupedUnwatchedMovies = computed(() => groupMoviesBySmartRanges(unwatchedReleased.value));
  // Helper to get date for any media (first_air_date for TV, release_date for movies)
  const getMediaDate = (media: MediaCache): string | null => {
    if (media.media_type === 'tv') {
      try {
        const data = JSON.parse(media.synopsis_cached_json_data || '{}');
        if (data.first_air_date) return data.first_air_date;
      } catch { /* ignore */ }
    }
    return media.release_date;
  };
  const showsWatchNext = computed(() => {
    return releasedWatchlist.value.filter(m => m[0].media_type === 'tv' && (m[1].watched_episode_count || 0) > 0);
  });
  const showsHaventStarted = computed(() => {
    const shows = releasedWatchlist.value.filter(m => m[0].media_type === 'tv' && (m[1].watched_episode_count || 0) === 0);
    // Sort: Newest first (descending by first_air_date)
    return [...shows].sort((a, b) => {
      const dateA = getMediaDate(a[0]) ? new Date(getMediaDate(a[0])!).getTime() : 0;
      const dateB = getMediaDate(b[0]) ? new Date(getMediaDate(b[0])!).getTime() : 0;
      return dateB - dateA;
    });
  });
  const showsUpcoming = computed(() => {
    return upcomingWatchlist.value.filter(m => m[0].media_type === 'tv');
  });
  const profileWatchedMovies = computed(() => watchedReleased.value);
  // All TV shows in watchlist (not started + in-progress + finished)
  const profileAllShows = computed(() => {
    return releasedWatchlist.value.filter(([media]) => media.media_type === 'tv');
  });
  // Determine a show's display status
  const getShowStatus = (media: MediaCache, wl: UserWatchlistItem): 'not_started' | 'watching' | 'finished' => {
    const watchedCount = wl.watched_episode_count ?? 0;
    if (watchedCount === 0) return 'not_started';
    try {
      const data = JSON.parse(media.synopsis_cached_json_data || '{}');
      const total = data.number_of_episodes;
      if (typeof total === 'number' && total > 0 && watchedCount >= total) return 'finished';
    } catch { /* ignore */ }
    return 'watching';
  };
  // --- Progress bar helpers for TV show cards ---
  const getWatchlistEntry = (mediaId: number): [MediaCache, UserWatchlistItem] | null => {
    const all = [...releasedWatchlist.value, ...upcomingWatchlist.value];
    return all.find(([m]) => m.media_id === mediaId) || null;
  };
  const getTvTotalEpisodes = (media: MediaCache): number | null => {
    if (media.media_type !== 'tv') return null;
    try {
      const data = JSON.parse(media.synopsis_cached_json_data || '{}');
      const total = data.number_of_episodes;
      if (typeof total === 'number' && total > 0) return total;
    } catch { /* ignore */ }
    return null;
  };
  const getTvWatchedCount = (mediaId: number): number => {
    const entry = getWatchlistEntry(mediaId);
    if (!entry) return 0;
    return entry[1].watched_episode_count ?? 0;
  };
  // Returns a 0-100 progress percentage or null if total unknown/unavailable
  const getTvProgressPercent = (media: MediaCache, watchedCount?: number): number | null => {
    if (media.media_type !== 'tv') return null;
    const total = getTvTotalEpisodes(media);
    if (!total || total <= 0) return null;
    const watched = typeof watchedCount === 'number' ? watchedCount : getTvWatchedCount(media.media_id);
    if (watched <= 0) return 0;
    const raw = Math.min(100, Math.max(0, (watched / total) * 100));
    return raw;
  };
  // Done TV shows: in watchlist + has watched episodes + no next episode remaining
  const showsDone = computed(() => {
    const nextIds = new Set(nextEpisodesToWatch.value.map((ep: any) => ep.media_id));
    const shows = releasedWatchlist.value.filter(([media, wl]) => {
      if (media.media_type !== 'tv') return false;
      const watchedCount = wl.watched_episode_count ?? 0;
      if (watchedCount <= 0) return false;
      // Not in next-to-watch list means no more episodes to watch = done
      return !nextIds.has(media.media_id);
    });
    // Sort: Newest first (descending by first_air_date)
    return [...shows].sort((a, b) => {
      const dateA = getMediaDate(a[0]) ? new Date(getMediaDate(a[0])!).getTime() : 0;
      const dateB = getMediaDate(b[0]) ? new Date(getMediaDate(b[0])!).getTime() : 0;
      return dateB - dateA;
    });
  });
  // Sorted next episodes for shows page sections
  const sortedWatchNextEpisodes = computed(() => {
    return nextEpisodesToWatch.value.filter(ep => !ep.is_havent_started);
  });
  const sortedHaventStartedEpisodes = computed(() => {
    const eps = nextEpisodesToWatch.value.filter(ep => ep.is_havent_started);
    // Sort by show's first_air_date DESC (newest first)
    return [...eps].sort((a: any, b: any) => {
      const entryA = getWatchlistEntry(a.media_id);
      const entryB = getWatchlistEntry(b.media_id);
      const dateA = entryA ? (getMediaDate(entryA[0]) ? new Date(getMediaDate(entryA[0])!).getTime() : 0) : 0;
      const dateB = entryB ? (getMediaDate(entryB[0]) ? new Date(getMediaDate(entryB[0])!).getTime() : 0) : 0;
      return dateB - dateA;
    });
  });
  const profileEpisodesWatched = computed(() =>
    releasedWatchlist.value.reduce((sum, [, wl]) => sum + (wl.watched_episode_count ?? 0), 0)
  );
  interface UserProfileData {
    name: string;
    avatar_data_url: string | null;
    cover_data_url: string | null;
  }
  const userProfile = ref<UserProfileData>({
    name: '',
    avatar_data_url: null,
    cover_data_url: null,
  });
  const isEditingProfileName = ref(false);
  const profileNameDraft = ref('');
  const avatarFileInput = ref<HTMLInputElement | null>(null);
  const coverFileInput = ref<HTMLInputElement | null>(null);
  // A Set because every poster asks this now
  const watchedMediaIds = computed(() => new Set(
    [...releasedWatchlist.value, ...upcomingWatchlist.value]
      .filter(([, item]) => item.status === 'watched')
      .map(([media]) => media.media_id)
  ));
  const isWatched = (mediaId: number) => watchedMediaIds.value.has(mediaId);
  const getRandomCount = () => {
    const min = 79;
    const max = 700000;
    const num = Math.floor(Math.random() * (max - min + 1)) + min;
    if (num >= 1000) {
      return (num / 1000).toFixed(1).replace(/\.0$/, '') + 'k';
    }
    return num.toString();
  };
  const getReleaseYear = (item: any): string | null => {
    const raw = item?.release_date || item?.first_air_date;
    if (!raw || typeof raw !== 'string') return null;
    const year = new Date(raw).getFullYear();
    return Number.isFinite(year) ? String(year) : null;
  };
  const fetchTrailer = async (mediaId: number, mediaType: string) => {
    try {
      const videos = await invoke('get_tmdb_videos', { mediaId, mediaType });
      const results = (videos as any).results || [];
      // Find a trailer (prefer official trailers first)
      const trailer = results.find((v: any) => v.type === 'Trailer' && v.site === 'YouTube') ||
                     results.find((v: any) => v.site === 'YouTube');
      if (trailer) {
        trailerKey.value = trailer.key;
      } else {
        trailerKey.value = null;
      }
    } catch (error) {
      console.error('Failed to fetch trailer:', error);
      trailerKey.value = null;
    }
  };
  const MIN_SIMILAR_VOTES = 50;
  // Titles the user already watched: movies marked watched, shows with any watched episode
  const seenWatchlist = computed(() =>
    [...releasedWatchlist.value, ...upcomingWatchlist.value]
      .filter(([, item]) => item.status === 'watched' || (item.watched_episode_count ?? 0) > 0)
  );
  const seenMediaKeys = computed(() => new Set(seenWatchlist.value.map(([media]) => `${media.media_type}-${media.media_id}`)));
  // How often each genre appears in what the user watched, from 0 to 1 (their top genre).
  // Per media type because TMDB's movie and tv genre ids differ.
  const genreTaste = computed(() => {
    const counts: Record<string, Map<number, number>> = {};
    for (const [media] of seenWatchlist.value) {
      const genres = (counts[media.media_type] ??= new Map());
      try {
        const data = JSON.parse(media.synopsis_cached_json_data || '{}');
        const ids: number[] = data.genres?.map((genre: any) => genre.id) ?? data.genre_ids ?? [];
        ids.forEach((id) => genres.set(id, (genres.get(id) ?? 0) + 1));
      } catch { /* a title with unreadable data just doesn't count */ }
    }
    for (const genres of Object.values(counts)) {
      const top = Math.max(...genres.values(), 1);
      genres.forEach((count, id) => genres.set(id, count / top));
    }
    return counts;
  });
  // Weighs TMDB's order and the user's taste equally: taste reorders the list, but a title
  // TMDB ranks far down can't jump to the top on genre alone.
  const rankByTaste = (items: any[], mediaType: string) => {
    const taste = genreTaste.value[mediaType];
    const score = (item: any, index: number) => {
      const relevance = 1 - index / items.length;
      const ids: number[] = item.genre_ids ?? [];
      const affinity = taste && ids.length > 0
        ? ids.reduce((sum, id) => sum + (taste.get(id) ?? 0), 0) / ids.length
        : 0;
      return relevance + affinity;
    };
    return items
      .map((item, index) => ({ item, score: score(item, index) }))
      .sort((a, b) => b.score - a.score)
      .map(({ item }) => item);
  };
  const fetchSimilarMedia = async (mediaId: number, mediaType: string) => {
    try {
      // Drops duplicates, the open title, and anything the user already watched
      const shownIds = new Set<number>([mediaId]);
      const isNewSuggestion = (m: any) => {
        if (shownIds.has(m.id) || seenMediaKeys.value.has(`${mediaType}-${m.id}`)) return false;
        shownIds.add(m.id);
        return true;
      };
      // Recommendations first: TMDB's "similar" matches very loosely (it has 20k+ results
      // for any title) and often returns unrelated or barely known titles.
      // Two pages, since hiding watched titles can empty most of the first one.
      const recommendationPages = await Promise.all([1, 2].map(async (page) => {
        try {
          const recommendations = await invoke('get_tmdb_recommendations', { mediaId, mediaType, page });
          return ((recommendations as any).results || []) as any[];
        } catch (e) {
          console.error('Failed to fetch recommendations:', e);
          return [];
        }
      }));
      let combined = recommendationPages.flat().filter(isNewSuggestion);
      // If not enough, top up with similar titles, skipping the obscure ones
      if (combined.length < 6) {
        try {
          const similar = await invoke('get_tmdb_similar', { mediaId, mediaType });
          const similarResults = ((similar as any).results || []) as any[];
          combined = [...combined, ...similarResults.filter((m) => m.vote_count >= MIN_SIMILAR_VOTES && isNewSuggestion(m))];
        } catch (e) {
          console.error('Failed to fetch similar media:', e);
        }
      }
      similarMedia.value = rankByTaste(combined, mediaType)
        .slice(0, 12) // Show max 12 items
        .map((m: any) => ({
          ...m,
          media_type: mediaType
        }));
    } catch (error) {
      console.error('Failed to fetch similar media:', error);
      similarMedia.value = [];
    }
  };
  const scrollLeft = () => {
    if (similarScrollRef.value) {
      similarScrollRef.value.scrollBy({ left: -300, behavior: 'smooth' });
    }
  };
  const scrollRight = () => {
    if (similarScrollRef.value) {
      similarScrollRef.value.scrollBy({ left: 300, behavior: 'smooth' });
    }
  };
  const restoreScrollPosition = (page: string) => {
    nextTick(() => {
      if (page === 'home' && homePageContainerRef.value && scrollPositions.value['home'] !== undefined) {
        homePageContainerRef.value.scrollTop = scrollPositions.value['home'];
      } else if (page === 'profile' && profilePageContainerRef.value && scrollPositions.value['profile'] !== undefined) {
        profilePageContainerRef.value.scrollTop = scrollPositions.value['profile'];
      } else if (page === 'shows' && showsPageContainerRef.value && scrollPositions.value['shows'] !== undefined) {
        showsPageContainerRef.value.scrollTop = scrollPositions.value['shows'];
      } else if (page === 'lists' && listsPageContainerRef.value && scrollPositions.value['lists'] !== undefined) {
        listsPageContainerRef.value.scrollTop = scrollPositions.value['lists'];
      } else if (page === 'list-view' && listViewPageContainerRef.value && scrollPositions.value['list-view'] !== undefined) {
        listViewPageContainerRef.value.scrollTop = scrollPositions.value['list-view'];
      } else if (page === 'discover' && discoverPageContainerRef.value && scrollPositions.value['discover'] !== undefined) {
        discoverPageContainerRef.value.scrollTop = scrollPositions.value['discover'];
      } else if (page === 'collection' && collectionPageContainerRef.value && scrollPositions.value['collection'] !== undefined) {
        collectionPageContainerRef.value.scrollTop = scrollPositions.value['collection'];
      } else if (page === 'person' && personPageContainerRef.value && scrollPositions.value['person'] !== undefined) {
        personPageContainerRef.value.scrollTop = scrollPositions.value['person'];
      }
      attachScrollListeners();
      updateScrollToTopVisibility();
    });
  };
  const navigateToPage = (newPage: string, resetSearch = false) => {
    // Save current page scroll position
    if (currentPage.value === 'home' && homePageContainerRef.value) {
      scrollPositions.value['home'] = homePageContainerRef.value.scrollTop;
    } else if (currentPage.value === 'profile' && profilePageContainerRef.value) {
      scrollPositions.value['profile'] = profilePageContainerRef.value.scrollTop;
    } else if (currentPage.value === 'shows' && showsPageContainerRef.value) {
      scrollPositions.value['shows'] = showsPageContainerRef.value.scrollTop;
    } else if (currentPage.value === 'lists' && listsPageContainerRef.value) {
      scrollPositions.value['lists'] = listsPageContainerRef.value.scrollTop;
    } else if (currentPage.value === 'list-view' && listViewPageContainerRef.value) {
      scrollPositions.value['list-view'] = listViewPageContainerRef.value.scrollTop;
    } else if (currentPage.value === 'discover' && discoverPageContainerRef.value) {
      scrollPositions.value['discover'] = discoverPageContainerRef.value.scrollTop;
    } else if (currentPage.value === 'collection' && collectionPageContainerRef.value) {
      scrollPositions.value['collection'] = collectionPageContainerRef.value.scrollTop;
    }
    // Leaving through the bottom nav abandons any actor-page back trail
    personReturnStack = [];
    // Change page
    currentPage.value = newPage;
    if (resetSearch) {
      searchQuery.value = '';
    }
    // Restore scroll for new page
    restoreScrollPosition(newPage);
  };
  const goBack = () => {
    if (mediaHistory.value.length > 0) {
      const previousMedia = mediaHistory.value.pop();
      selectedMedia.value = previousMedia;
      activeDetailsTab.value = 'about';
      // Fetch trailer and similar media for previous media
      fetchTrailer(previousMedia.id, previousMedia.media_type);
      fetchSimilarMedia(previousMedia.id, previousMedia.media_type);
    } else {
      const previousPage = detailsReturnPage.value;
      currentPage.value = previousPage;
      mediaHistory.value = [];
      restoreScrollPosition(previousPage);
    }
  };
  const openTrailer = () => {
    if (trailerKey) {
      showTrailerModal.value = true;
    } else {
      // If no trailer found, open YouTube search
      const searchQuery = encodeURIComponent(`${selectedMedia.value.title || selectedMedia.value.name} trailer`);
      window.open(`https://www.youtube.com/results?search_query=${searchQuery}`, '_blank');
    }
  };
  const openMediaDetails = async (item: any, mediaType?: string) => {
    // Save scroll position before leaving current page!
    if (currentPage.value === 'home' && homePageContainerRef.value) {
      scrollPositions.value['home'] = homePageContainerRef.value.scrollTop;
    } else if (currentPage.value === 'profile' && profilePageContainerRef.value) {
      scrollPositions.value['profile'] = profilePageContainerRef.value.scrollTop;
    } else if (currentPage.value === 'shows' && showsPageContainerRef.value) {
      scrollPositions.value['shows'] = showsPageContainerRef.value.scrollTop;
    } else if (currentPage.value === 'lists' && listsPageContainerRef.value) {
      scrollPositions.value['lists'] = listsPageContainerRef.value.scrollTop;
    } else if (currentPage.value === 'list-view' && listViewPageContainerRef.value) {
      scrollPositions.value['list-view'] = listViewPageContainerRef.value.scrollTop;
    } else if (currentPage.value === 'discover' && discoverPageContainerRef.value) {
      scrollPositions.value['discover'] = discoverPageContainerRef.value.scrollTop;
    } else if (currentPage.value === 'collection' && collectionPageContainerRef.value) {
      scrollPositions.value['collection'] = collectionPageContainerRef.value.scrollTop;
    } else if (currentPage.value === 'person' && personPageContainerRef.value) {
      scrollPositions.value['person'] = personPageContainerRef.value.scrollTop;
    }
    // If item has synopsis_cached_json_data (from watchlist), parse it to get full TMDB data
    let fullMediaData = item;
    if (item.synopsis_cached_json_data) {
      try {
        fullMediaData = JSON.parse(item.synopsis_cached_json_data);
      } catch (e) {
        console.error('Failed to parse cached media data:', e);
      }
    }
    // Ensure poster_path is preserved from the original item if not in fullMediaData
    if (item.poster_path && !fullMediaData.poster_path) {
      fullMediaData.poster_path = item.poster_path;
    }
    const newMedia = {
      ...fullMediaData,
      id: item.id || item.media_id, // Normalize ID
      media_type: mediaType || item.media_type || (item.title ? 'movie' : 'tv')
    };
    // Push current media to history if we're already in details page, otherwise clear history
    if (currentPage.value === 'details' && selectedMedia.value) {
      mediaHistory.value.push(selectedMedia.value);
    } else {
      mediaHistory.value = [];
      // Remember where details was opened from, so Back returns there
      detailsReturnPage.value = currentPage.value;
    }
    selectedMedia.value = newMedia;
    currentPage.value = 'details';
    activeDetailsTab.value = 'about'; // Reset to About tab when opening new media
    // Fetch trailer
    const mediaId = selectedMedia.value.id;
    const type = selectedMedia.value.media_type;
    fetchTrailer(mediaId, type);
    // Fetch similar media
    fetchSimilarMedia(mediaId, type);
    // Fetch TV seasons if it's a TV show
    if (type === 'tv') {
      fetchTVSeasons(mediaId);
    }
  };
  const fetchTVSeasons = async (mediaId: number) => {
    try {
      tvSeasons.value = [];
      watchedEpisodes.value.clear();
      // Get seasons
      const data = await invoke('get_tv_seasons', { mediaId });
      if (data) {
        // Update selectedMedia with full TMDB data to get backdrop, poster, overview, etc.
        if (selectedMedia.value && selectedMedia.value.id === mediaId) {
          selectedMedia.value = {
            ...selectedMedia.value,
            ...data,
            media_type: 'tv'
          };
        }
      }
      if (data.seasons) {
        const seasons = data.seasons;
        seasons.sort((a: any, b: any) => {
          if (a.season_number === 0) return 1;
          if (b.season_number === 0) return -1;
          return a.season_number - b.season_number;
        });
        tvSeasons.value = seasons;
      }
      // Get watched episodes
      const watched: any[] = await invoke('get_watched_episodes', { mediaId });
      const newWatched = new Set<string>();
      for (const ep of watched) {
        newWatched.add(`${ep.season_number}-${ep.episode_number}`);
      }
      watchedEpisodes.value = newWatched;
    } catch (e) {
      console.error('Error fetching TV seasons:', e);
    }
  };
  const toggleEpisode = async (mediaId: number, seasonNumber: number, episodeNumber: number) => {
    try {
      await invoke('toggle_episode_watched', { mediaId, seasonNumber, episodeNumber });
      const key = `${seasonNumber}-${episodeNumber}`;
      if (watchedEpisodes.value.has(key)) {
        watchedEpisodes.value.delete(key);
      } else {
        watchedEpisodes.value.add(key);
      }
      // Reload dashboard to update counts
      await loadDashboard();
      await loadNextEpisodesToWatch();
      await loadStats();
    } catch (e) {
      console.error('Error toggling episode:', e);
    }
  };
  // --- Cast of the open movie/show (every way of changing selectedMedia goes through this watch) --- //
  const MAX_CAST = 20;
  const selectedMediaCast = ref<any[]>([]);
  // Cache lets the row render at once when coming back from an actor page, keeping the scroll position
  const castCache = new Map<string, any[]>();
  let castRequestId = 0;
  watch(
    () => (selectedMedia.value ? `${selectedMedia.value.media_type}-${selectedMedia.value.id}` : null),
    async (key) => {
      const requestId = ++castRequestId;
      selectedMediaCast.value = (key && castCache.get(key)) || [];
      if (!key || castCache.has(key)) return;
      try {
        const { id: mediaId, media_type: mediaType } = selectedMedia.value;
        const data: any = await invoke('get_tmdb_credits', { mediaId, mediaType });
        const cast = (data.cast ?? []).slice(0, MAX_CAST);
        castCache.set(key, cast);
        if (requestId === castRequestId) {
          selectedMediaCast.value = cast;
        }
      } catch (e) {
        console.error('Error fetching cast:', e);
      }
    }
  );
  // --- Single episode page (opened from the show's episodes list) --- //
  const selectedEpisode = ref<any>(null);
  let detailsScrollY = 0;
  let episodeRequestId = 0;
  const openEpisodeDetails = async (seasonNumber: number, episode: any) => {
    const mediaId = selectedMedia.value.id;
    const requestId = ++episodeRequestId;
    detailsScrollY = window.scrollY;
    // Show what the list already has right away; it also covers offline use
    const opened = { ...episode, season_number: seasonNumber };
    selectedEpisode.value = opened;
    currentPage.value = 'episode';
    nextTick(() => window.scrollTo(0, 0));
    try {
      const data: any = await invoke('get_tv_episode_details', {
        mediaId,
        seasonNumber,
        episodeNumber: episode.episode_number,
      });
      // Ignore the response if the user already moved to another episode
      if (requestId === episodeRequestId) {
        selectedEpisode.value = { ...opened, ...data };
      }
    } catch (e) {
      console.error('Error fetching episode details:', e);
    }
  };
  const closeEpisodeDetails = () => {
    currentPage.value = 'details';
    nextTick(() => window.scrollTo(0, detailsScrollY));
  };
  // --- Actor page (opened from a cast or guest stars row) --- //
  const selectedPerson = ref<any>(null);
  // Each open remembers the page it came from. It is a stack because a movie opened
  // from an actor page can lead to another actor, and Back must unwind them in order.
  let personReturnStack: any[] = [];
  let personRequestId = 0;
  const openPersonDetails = async (person: any) => {
    const requestId = ++personRequestId;
    personReturnStack.push({
      page: currentPage.value,
      media: selectedMedia.value,
      mediaHistory: mediaHistory.value,
      detailsReturnPage: detailsReturnPage.value,
      episode: selectedEpisode.value,
      person: selectedPerson.value,
      personScroll: scrollPositions.value['person'],
      detailsTab: activeDetailsTab.value,
      expandedSeason: expandedSeason.value,
      seasonEpisodes: seasonEpisodes.value,
      detailsScrollY,
      scrollY: window.scrollY,
    });
    delete scrollPositions.value['person']; // a freshly opened actor starts at the top
    const opened = { ...person };
    selectedPerson.value = opened;
    currentPage.value = 'person';
    window.scrollTo(0, 0);
    restoreScrollPosition('person');
    try {
      const data = await invoke('get_person_details', { personId: person.id }) as any;
      if (requestId === personRequestId) {
        selectedPerson.value = { ...opened, ...data, loaded: true };
      }
    } catch (e) {
      console.error('Error fetching person details:', e);
      if (requestId === personRequestId) {
        selectedPerson.value = { ...opened, failed: true };
      }
    }
  };
  const closePersonDetails = () => {
    personRequestId++; // a response still on its way belongs to the page being closed
    const back = personReturnStack.pop();
    if (!back) {
      navigateToPage('home');
      return;
    }
    const mediaChanged = selectedMedia.value?.id !== back.media?.id
      || selectedMedia.value?.media_type !== back.media?.media_type;
    selectedMedia.value = back.media;
    mediaHistory.value = back.mediaHistory;
    detailsReturnPage.value = back.detailsReturnPage;
    selectedEpisode.value = back.episode;
    selectedPerson.value = back.person;
    scrollPositions.value['person'] = back.personScroll;
    activeDetailsTab.value = back.detailsTab;
    expandedSeason.value = back.expandedSeason;
    seasonEpisodes.value = back.seasonEpisodes;
    detailsScrollY = back.detailsScrollY;
    currentPage.value = back.page;
    // Reload what belongs to the old title only if another title was opened in between
    if (mediaChanged && back.media) {
      fetchTrailer(back.media.id, back.media.media_type);
      fetchSimilarMedia(back.media.id, back.media.media_type);
      if (back.media.media_type === 'tv') {
        fetchTVSeasons(back.media.id);
      }
    }
    nextTick(() => window.scrollTo(0, back.scrollY));
  };
  const openGoogleSearch = async (query: string) => {
    try {
      await invoke('open_google_search', { query });
    } catch (e) {
      console.error('Error opening Google search:', e);
    }
  };
  const toggleSeason = async (seasonNumber: number, mediaId: number) => {
    if (expandedSeason.value === seasonNumber) {
      expandedSeason.value = null;
      seasonEpisodes.value = [];
    } else {
      expandedSeason.value = seasonNumber;
      seasonEpisodes.value = [];
      try {
        const data: any = await invoke('get_tv_season_episodes', { mediaId, seasonNumber });
        if (data.episodes) {
          seasonEpisodes.value = data.episodes;
        }
      } catch (e) {
        console.error(e);
      }
    }
  };
  const markSeasonAsWatched = async (mediaId: number, seasonNumber: number) => {
    try {
      const data: any = await invoke('get_tv_season_episodes', { mediaId, seasonNumber });
      if (data.episodes) {
        for (const ep of data.episodes) {
          const key = `${seasonNumber}-${ep.episode_number}`;
          if (!watchedEpisodes.value.has(key)) {
            await invoke('toggle_episode_watched', { mediaId, seasonNumber, episodeNumber: ep.episode_number });
            watchedEpisodes.value.add(key);
          }
        }
        await loadDashboard();
        await loadNextEpisodesToWatch();
        await loadStats();
      }
    } catch (e) {
      console.error('Error marking season as watched:', e);
    }
  };
  const unmarkSeasonAsWatched = async (mediaId: number, seasonNumber: number) => {
    try {
      const data: any = await invoke('get_tv_season_episodes', { mediaId, seasonNumber });
      if (data.episodes) {
        for (const ep of data.episodes) {
          const key = `${seasonNumber}-${ep.episode_number}`;
          if (watchedEpisodes.value.has(key)) {
            await invoke('toggle_episode_watched', { mediaId, seasonNumber, episodeNumber: ep.episode_number });
            watchedEpisodes.value.delete(key);
          }
        }
        await loadDashboard();
        await loadNextEpisodesToWatch();
        await loadStats();
      }
    } catch (e) {
      console.error('Error unmarking season as watched:', e);
    }
  };
  const showUnwatchConfirm = ref(false);
  const seasonToUnwatch = ref<{ mediaId: number; seasonNumber: number } | null>(null);
  const handleSeasonCheckClick = (mediaId: number, seasonNumber: number) => {
    const watchedCount = Array.from(watchedEpisodes.value).filter(k => k.startsWith(seasonNumber + '-')).length;
    const totalCount = tvSeasons.value.find((s: any) => s.season_number === seasonNumber)?.episode_count || 0;
    if (watchedCount === totalCount && totalCount > 0) {
      // All episodes watched - show confirmation to unwatch
      seasonToUnwatch.value = { mediaId, seasonNumber };
      showUnwatchConfirm.value = true;
    } else {
      // Not all watched - mark all as watched
      markSeasonAsWatched(mediaId, seasonNumber);
    }
  };
  const confirmUnwatchSeason = () => {
    if (seasonToUnwatch.value) {
      unmarkSeasonAsWatched(seasonToUnwatch.value.mediaId, seasonToUnwatch.value.seasonNumber);
      showUnwatchConfirm.value = false;
      seasonToUnwatch.value = null;
    }
  };
  const showResetConfirm = ref(false);
  const resetDatabase = async () => {
    try {
      await invoke('reset_database');
      // Reset all reactive state on the frontend too!
      searchResults.value = [];
      selectedMedia.value = null;
      currentPage.value = 'home';
      activeDetailsTab.value = 'about';
      activeWatchlistTab.value = 'upcoming';
      watchedEpisodes.value = new Set();
      showResetConfirm.value = false;
      // Reload everything!
      await loadDashboard();
      await loadNextEpisodesToWatch();
      await loadUserProfile();
      await loadFavorites();
      await loadDownloaded();
      await loadLists();
    } catch (error) {
      console.error('Reset database error:', error);
    }
  };
  const handleExportBackup = async () => {
    isExporting.value = true;
    backupStatus.value = { type: '', message: '' };
    try {
      await invoke('export_database');
      backupStatus.value = { type: 'success', message: 'Database backup exported successfully!' };
      setTimeout(() => {
        if (backupStatus.value.type === 'success') {
          backupStatus.value = { type: '', message: '' };
        }
      }, 4000);
    } catch (error: any) {
      if (error !== 'Export cancelled by user') {
        backupStatus.value = { type: 'error', message: `Export failed: ${error}` };
      }
    } finally {
      isExporting.value = false;
    }
  };
  const handleImportBackup = async () => {
    showImportConfirm.value = false;
    isImporting.value = true;
    backupStatus.value = { type: '', message: '' };
    try {
      await invoke('import_database');
      backupStatus.value = { type: 'success', message: 'Database backup imported successfully! Reloading data...' };
      // Reset all reactive state on the frontend too!
      searchResults.value = [];
      selectedMedia.value = null;
      watchedEpisodes.value = new Set();
      // Reload everything!
      await loadDashboard();
      await loadNextEpisodesToWatch();
      await loadUserProfile();
      await loadFavorites();
      await loadDownloaded();
      await loadLists();
      setTimeout(() => {
        if (backupStatus.value.type === 'success') {
          backupStatus.value = { type: '', message: '' };
        }
      }, 5000);
    } catch (error: any) {
      if (error !== 'Import cancelled by user') {
        backupStatus.value = { type: 'error', message: `Import failed: ${error}` };
      }
    } finally {
      isImporting.value = false;
    }
  };
  const search = async () => {
    if (!searchQuery.value.trim()) return;
    loading.value = true;
    console.log('isTauri:', isTauri);
    console.log('Searching for:', searchQuery.value);
    try {
      const results = await invoke('search_tmdb_api', { query: searchQuery.value });
      console.log('Results:', results);
      searchResults.value = (results.results || []).map((item: any) => ({
        ...item,
        randomCount: getRandomCount(),
      }));
    } catch (error) {
      console.error('Search error:', error);
    } finally {
      loading.value = false;
    }
  };
  const addToWatchlist = async (mediaId: number, mediaType: string) => {
    try {
      await invoke('add_media_to_watchlist', { mediaId, mediaType });
      if (tmdbSessionId.value) {
        await toggleTmdbWatchlist(mediaId, mediaType, true);
      }
      await loadDashboard();
      if (mediaType === 'tv') {
        await loadNextEpisodesToWatch();
      }
      await loadStats();
    } catch (error) {
      console.error('Add to watchlist error:', error);
    }
  };
  const removeFromWatchlist = async (mediaId: number, mediaType: string) => {
    try {
      const wasFavorite = favoriteMediaIds.value.has(mediaId);
      await invoke('remove_from_watchlist', { mediaId });
      if (tmdbSessionId.value) {
        await toggleTmdbWatchlist(mediaId, mediaType, false);
        if (wasFavorite) {
          await toggleTmdbFavorite(mediaId, mediaType, false);
        }
      }
      if (wasFavorite) {
        await loadFavorites();
      }
      await loadDashboard();
      if (mediaType === 'tv') {
        await loadNextEpisodesToWatch();
      }
      await loadStats();
    } catch (error) {
      console.error('Remove from watchlist error:', error);
    }
  };
  const markAsWatched = async (mediaId: number) => {
    try {
      await invoke('mark_as_watched', { mediaId });
      await loadDownloaded(); // marking watched also clears the downloaded mark
      await loadDashboard();
      await loadStats();
    } catch (error) {
      console.error('Mark as watched error:', error);
    }
  };
  const markAsToWatch = async (mediaId: number) => {
    try {
      await invoke('mark_as_to_watch', { mediaId });
      await loadDashboard();
      await loadStats();
    } catch (error) {
      console.error('Mark as to watch error:', error);
    }
  };
  const toggleWatchedStatus = async (mediaId: number) => {
    if (isWatched(mediaId)) {
      await markAsToWatch(mediaId);
    } else {
      await markAsWatched(mediaId);
    }
  };
  // Eye button on a movie poster: asks first, then marks without opening the movie
  const watchConfirm = ref<{ mediaId: number; title?: string; watched: boolean } | null>(null);
  const askWatchConfirm = (mediaId: number, title?: string) => {
    watchConfirm.value = { mediaId, title, watched: isWatched(mediaId) };
  };
  const confirmWatch = async () => {
    if (!watchConfirm.value) return;
    const { mediaId, watched } = watchConfirm.value;
    watchConfirm.value = null;
    if (watched) {
      await markAsToWatch(mediaId);
      return;
    }
    // Movies from search or an actor's page may not be in the watchlist yet
    if (!watchlistMediaIds.value.has(mediaId)) {
      await addToWatchlist(mediaId, 'movie');
    }
    await markAsWatched(mediaId);
  };
  const loadDashboard = async () => {
    try {
      const dashboard = await invoke('get_watchlist_dashboard');
      releasedWatchlist.value = dashboard.released_watchlist;
      upcomingWatchlist.value = dashboard.upcoming_watchlist;
    } catch (error) {
      console.error('Load dashboard error:', error);
    }
  };
  const loadUpcomingEpisodes = async () => {
    try {
      const result = await invoke('get_upcoming_episodes');
      upcomingEpisodes.value = result.upcoming_episodes || [];
    } catch (error) {
      console.error('Load upcoming episodes error:', error);
    }
  };
  const loadNextEpisodesToWatch = async () => {
    isLoadingNextEpisodes.value = true;
    try {
      const result = await invoke('get_next_episodes_to_watch');
      nextEpisodesToWatch.value = result.next_episodes || [];
    } catch (error) {
      console.error('Load next episodes to watch error:', error);
    } finally {
      isLoadingNextEpisodes.value = false;
    }
  };
  const getDaysUntilRelease = (releaseDate: string | null) => {
    if (!releaseDate) return null;
    const release = new Date(releaseDate);
    const today = new Date();
    const diff = release.getTime() - today.getTime();
    return Math.ceil(diff / (1000 * 3600 * 24));
  };
  const getDaysUntilEpisode = (airDate: string | null) => {
    if (!airDate) return null;
    const air = new Date(airDate);
    const today = new Date();
    const diff = air.getTime() - today.getTime();
    const days = Math.ceil(diff / (1000 * 3600 * 24));
    return days;
  };
  // --- TMDB Account Functions --- //
  async function fetchTmdbAccountDetails() {
    try {
      const account = await invoke('get_tmdb_account_details');
      tmdbAccount.value = account;
    } catch (error) {
      console.error('Fetch TMDB account details error:', error);
    }
  }
  async function checkTmdbSession() {
    try {
      const session = await invoke('get_saved_tmdb_session');
      tmdbSessionId.value = session;
      if (session) {
        await fetchTmdbAccountDetails();
      }
    } catch (error) {
      console.error('Check TMDB session error:', error);
    }
  }
  async function startTmdbAuth() {
    isAuthenticating.value = true;
    try {
      const token = await invoke('get_tmdb_request_token');
      pendingRequestToken.value = token;
      await invoke('open_tmdb_auth_url', { requestToken: token });
    } catch (error) {
      console.error('Start TMDB auth error:', error);
      isAuthenticating.value = false;
    }
  }
  async function completeTmdbAuth() {
    if (!pendingRequestToken.value) return;
    try {
      const sessionId = await invoke('create_tmdb_session', { requestToken: pendingRequestToken.value });
      tmdbSessionId.value = sessionId;
      pendingRequestToken.value = null;
      isAuthenticating.value = false;
      await fetchTmdbAccountDetails();
    } catch (error) {
      console.error('Complete TMDB auth error:', error);
      isAuthenticating.value = false;
    }
  }
  async function toggleTmdbFavorite(mediaId: number, mediaType: string, isFavorite: boolean) {
    try {
      await invoke('add_to_tmdb_favorites', { mediaId, mediaType, favorite: isFavorite });
    } catch (error) {
      console.error('Toggle TMDB favorite error:', error);
    }
  }
  async function toggleTmdbWatchlist(mediaId: number, mediaType: string, inWatchlist: boolean) {
    try {
      await invoke('add_to_tmdb_watchlist', { mediaId, mediaType, watchlist: inWatchlist });
    } catch (error) {
      console.error('Toggle TMDB watchlist error:', error);
    }
  }
  const toggleFavorite = async (mediaId: number, mediaType: string) => {
    try {
      const isNowFavorited = await invoke('toggle_favorite', { mediaId, mediaType }) as boolean;
      if (isNowFavorited) {
        favoriteMediaIds.value.add(mediaId);
      } else {
        favoriteMediaIds.value.delete(mediaId);
      }
      // Also sync with TMDB if connected
      if (tmdbSessionId.value) {
        await toggleTmdbFavorite(mediaId, mediaType, isNowFavorited);
      }
      await loadFavorites();
    } catch (error) {
      console.error('Toggle favorite error:', error);
    }
  };
  const isFavorite = (mediaId: number) => {
    return favoriteMediaIds.value.has(mediaId);
  };
  const loadFavorites = async () => {
    try {
      const items: FavoriteItem[] = await invoke('get_favorites');
      favoriteItems.value = items;
      favoriteMediaIds.value = new Set(items.map(item => item.media_id));
    } catch (error) {
      console.error('Load favorites error:', error);
    }
  };
  // --- Movie selection: kept while moving between pages, then saved to a text file --- //
  interface SelectedMovie {
    mediaId: number;
    title: string;
    year: string;
  }
  const selectedMovies = ref<SelectedMovie[]>([]);
  const selectedMovieIds = computed(() => new Set(selectedMovies.value.map(movie => movie.mediaId)));
  const selectionStatus = ref('');
  let selectionStatusTimer: ReturnType<typeof setTimeout> | undefined;
  const showSelectionStatus = (message: string) => {
    selectionStatus.value = message;
    clearTimeout(selectionStatusTimer);
    selectionStatusTimer = setTimeout(() => { selectionStatus.value = ''; }, 4000);
  };
  const removeSelectedMovie = (mediaId: number) => {
    selectedMovies.value = selectedMovies.value.filter(movie => movie.mediaId !== mediaId);
  };
  const toggleMovieSelection = (mediaId: number, title: string, releaseDate?: string | null) => {
    if (selectedMovieIds.value.has(mediaId)) {
      removeSelectedMovie(mediaId);
    } else {
      selectedMovies.value = [...selectedMovies.value, { mediaId, title, year: (releaseDate ?? '').slice(0, 4) }];
    }
  };
  const clearMovieSelection = () => {
    selectedMovies.value = [];
  };
  const saveSelectionToFile = async () => {
    const count = selectedMovies.value.length;
    // One "Title (Year)" per line; CRLF so every Windows editor shows the lines
    const contents = selectedMovies.value
      .map(movie => (movie.year ? `${movie.title} (${movie.year})` : movie.title))
      .join('\r\n');
    try {
      await invoke('save_text_file', { defaultName: 'selected-movies.txt', contents });
      clearMovieSelection();
      showSelectionStatus(`Saved ${count} ${count === 1 ? 'movie' : 'movies'}`);
    } catch (error: any) {
      if (error !== 'Save cancelled by user') {
        showSelectionStatus(`Save failed: ${error}`);
      }
    }
  };
  // --- Downloaded movies --- //
  const loadDownloaded = async () => {
    try {
      downloadedMovies.value = await invoke('get_downloaded_movies') as MediaCache[];
    } catch (error) {
      console.error('Load downloaded error:', error);
    }
  };
  const toggleDownloaded = async (mediaId: number) => {
    try {
      await invoke('toggle_downloaded', { mediaId });
      await loadDownloaded();
    } catch (error) {
      console.error('Toggle downloaded error:', error);
    }
  };
  // Movies only: TMDB movie and tv ids can overlap
  const isDownloaded = (mediaId: number, mediaType: string) =>
    mediaType === 'movie' && downloadedMovieIds.value.has(mediaId);
  // --- List Functions --- //
  const loadListPreviews = async () => {
    const previews: Record<number, ListItem[]> = {};
    await Promise.all(userLists.value.map(async (list) => {
      try {
        const items: ListItem[] = await invoke('get_list_items', { listId: list.list_id });
        previews[list.list_id] = items.slice(0, 6);
      } catch (error) {
        console.error(`Load preview for list ${list.name} failed:`, error);
        previews[list.list_id] = [];
      }
    }));
    listPreviewItems.value = previews;
  };
  const loadLists = async () => {
    try {
      const lists: UserList[] = await invoke('get_lists');
      userLists.value = lists;
      await loadListPreviews();
    } catch (error) {
      console.error('Load lists error:', error);
    }
  };
  const createNewList = async () => {
    if (!newListName.value.trim()) return;
    try {
      await invoke('create_list', { name: newListName.value.trim() });
      newListName.value = '';
      showCreateListModal.value = false;
      await loadLists();
    } catch (error) {
      console.error('Create list error:', error);
    }
  };
  const openRenameList = (list: UserList) => {
    listToRename.value = list;
    renameListName.value = list.name;
    showRenameListModal.value = true;
  };
  const confirmRenameList = async () => {
    if (!listToRename.value || !renameListName.value.trim()) return;
    try {
      await invoke('rename_list', { listId: listToRename.value.list_id, name: renameListName.value.trim() });
      showRenameListModal.value = false;
      listToRename.value = null;
      await loadLists();
    } catch (error) {
      console.error('Rename list error:', error);
    }
  };
  const confirmDeleteList = async () => {
    if (!listToDelete.value) return;
    try {
      await invoke('delete_list', { listId: listToDelete.value.list_id });
      showDeleteListConfirm.value = false;
      listToDelete.value = null;
      if (selectedList.value?.list_id === listToDelete.value?.list_id) {
        selectedList.value = null;
        currentListPage.value = 'lists';
      }
      await loadLists();
    } catch (error) {
      console.error('Delete list error:', error);
    }
  };
  const viewList = async (list: UserList) => {
    selectedList.value = list;
    currentPage.value = 'list-view';
    try {
      const items: ListItem[] = await invoke('get_list_items', { listId: list.list_id });
      selectedListItems.value = items;
    } catch (error) {
      console.error('Load list items error:', error);
    }
  };
  const addMediaToList = async (listId: number) => {
    if (!selectedMedia.value) return;
    try {
      await invoke('add_to_list', { listId, mediaId: selectedMedia.value.id, mediaType: selectedMedia.value.media_type });
      showAddToListModal.value = false;
      await loadLists();
    } catch (error) {
      console.error('Add to list error:', error);
    }
  };
  const toggleMediaInList = async (listId: number) => {
    if (!selectedMedia.value) return;
    const isInList = currentMediaInListIds.value.has(listId);
    try {
      if (isInList) {
        await invoke('remove_from_list', { listId, mediaId: selectedMedia.value.id });
        // Immediate optimistic update
        const next = new Set(currentMediaInListIds.value);
        next.delete(listId);
        currentMediaInListIds.value = next;
      } else {
        await invoke('add_to_list', { listId, mediaId: selectedMedia.value.id, mediaType: selectedMedia.value.media_type });
        // Immediate optimistic update
        const next = new Set(currentMediaInListIds.value);
        next.add(listId);
        currentMediaInListIds.value = next;
        // Added: done, close the picker (removing keeps it open)
        showAddToListModal.value = false;
      }
      await loadLists();
    } catch (error) {
      console.error('Toggle media in list error:', error);
    }
  };
  const mediaInListIds = computed(() => currentMediaInListIds.value);
  const isCurrentMediaInAnyList = computed(() => mediaInListIds.value.size > 0);
  const removeMediaFromList = async (mediaId: number) => {
    if (!selectedList.value) return;
    try {
      await invoke('remove_from_list', { listId: selectedList.value.list_id, mediaId });
      selectedListItems.value = selectedListItems.value.filter(item => item.media_id !== mediaId);
      // Update count
      if (selectedList.value) {
        selectedList.value.item_count = selectedListItems.value.length;
      }
      await loadLists();
    } catch (error) {
      console.error('Remove from list error:', error);
    }
  };
  // Genre pages (built from the library, see GenreView.vue)
  const selectedGenre = ref<string | null>(null);
  const openGenre = (genre: string) => {
    if (listsPageContainerRef.value) {
      scrollPositions.value['lists'] = listsPageContainerRef.value.scrollTop;
    }
    selectedGenre.value = genre;
    currentPage.value = 'genre';
  };
  const goBackFromGenre = () => {
    currentPage.value = 'lists';
    selectedGenre.value = null;
    restoreScrollPosition('lists');
  };
  // Favorite actors page (see ActorsView.vue), opened from the Lists page or the Profile's Lists row
  let actorsReturnPage = 'lists';
  const openFavoritePeople = () => {
    actorsReturnPage = currentPage.value === 'profile' ? 'profile' : 'lists';
    if (actorsReturnPage === 'profile' && profilePageContainerRef.value) {
      scrollPositions.value['profile'] = profilePageContainerRef.value.scrollTop;
    } else if (listsPageContainerRef.value) {
      scrollPositions.value['lists'] = listsPageContainerRef.value.scrollTop;
    }
    currentPage.value = 'actors';
  };
  const goBackFromFavoritePeople = () => {
    currentPage.value = actorsReturnPage;
    restoreScrollPosition(actorsReturnPage);
  };
  const goBackToLists = () => {
    // Save list-view scroll position
    if (listViewPageContainerRef.value) {
      scrollPositions.value['list-view'] = listViewPageContainerRef.value.scrollTop;
    }
    // Change page to lists and clear selected list
    currentPage.value = 'lists';
    selectedList.value = null;
    selectedListItems.value = [];
    // Restore lists page scroll position
    restoreScrollPosition('lists');
  };
  const loadUserProfile = async () => {
    try {
      const profile = await invoke('get_user_profile') as UserProfileData;
      userProfile.value = {
        name: profile?.name || '',
        avatar_data_url: profile?.avatar_data_url || null,
        cover_data_url: profile?.cover_data_url || null,
      };
      profileNameDraft.value = userProfile.value.name;
    } catch (error) {
      console.error('Load user profile error:', error);
    }
  };
  const persistUserProfile = async (next: UserProfileData) => {
    try {
      const saved = await invoke('save_user_profile', { profile: next }) as UserProfileData;
      userProfile.value = {
        name: saved?.name || '',
        avatar_data_url: saved?.avatar_data_url || null,
        cover_data_url: saved?.cover_data_url || null,
      };
    } catch (error) {
      console.error('Save user profile error:', error);
    }
  };
  const startEditProfileName = () => {
    profileNameDraft.value = userProfile.value.name;
    isEditingProfileName.value = true;
  };
  const saveProfileName = async () => {
    const name = profileNameDraft.value.trim();
    isEditingProfileName.value = false;
    await persistUserProfile({ ...userProfile.value, name });
  };
  const cancelEditProfileName = () => {
    profileNameDraft.value = userProfile.value.name;
    isEditingProfileName.value = false;
  };
  const readImageAsDataUrl = (file: File): Promise<string> =>
    new Promise((resolve, reject) => {
      const reader = new FileReader();
      reader.onload = () => resolve(String(reader.result));
      reader.onerror = () => reject(reader.error);
      reader.readAsDataURL(file);
    });
  const onAvatarSelected = async (event: Event) => {
    const input = event.target as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;
    try {
      const dataUrl = await readImageAsDataUrl(file);
      await persistUserProfile({ ...userProfile.value, avatar_data_url: dataUrl });
    } catch (error) {
      console.error('Avatar upload error:', error);
    } finally {
      input.value = '';
    }
  };
  const onCoverSelected = async (event: Event) => {
    const input = event.target as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;
    try {
      const dataUrl = await readImageAsDataUrl(file);
      await persistUserProfile({ ...userProfile.value, cover_data_url: dataUrl });
    } catch (error) {
      console.error('Cover upload error:', error);
    } finally {
      input.value = '';
    }
  };
  const handleKeyDown = (event: KeyboardEvent) => {
    // Input guard: don't trigger shortcuts if focused on input/textarea
    const target = event.target as HTMLElement;
    const isInput = target.tagName === 'INPUT' || target.tagName === 'TEXTAREA';
    // --- Escape / Backspace for back navigation ---
    if (event.key === 'Escape' || (event.key === 'Backspace' && !isInput)) {
      if (showTrailerModal.value) {
        showTrailerModal.value = false;
        return;
      }
      if (showCreateListModal.value) {
        showCreateListModal.value = false;
        return;
      }
      if (showRenameListModal.value) {
        showRenameListModal.value = false;
        return;
      }
      if (showDeleteListConfirm.value) {
        showDeleteListConfirm.value = false;
        return;
      }
      if (showAddToListModal.value) {
        showAddToListModal.value = false;
        return;
      }
      if (showImportConfirm.value) {
        showImportConfirm.value = false;
        return;
      }
      if (showResetConfirm.value) {
        showResetConfirm.value = false;
        return;
      }
      if (showUnwatchConfirm.value) {
        showUnwatchConfirm.value = false;
        return;
      }
      if (watchConfirm.value) {
        watchConfirm.value = null;
        return;
      }
      // If no modals open, go back
      if (currentPage.value === 'episode') {
        closeEpisodeDetails();
      } else if (currentPage.value === 'person') {
        closePersonDetails();
      } else if (mediaHistory.value.length > 0) {
        const previousMedia = mediaHistory.value.pop();
        selectedMedia.value = previousMedia;
        if (previousMedia) {
          fetchTrailer(previousMedia.id, previousMedia.media_type);
          fetchSimilarMedia(previousMedia.id, previousMedia.media_type);
        } else {
          const previousPage = detailsReturnPage.value;
          currentPage.value = previousPage;
          restoreScrollPosition(previousPage);
        }
      } else if (currentPage.value !== 'home') {
        // From details go back to the page it was opened from; elsewhere go home
        const previousPage = currentPage.value === 'details'
          ? detailsReturnPage.value
          : currentPage.value === 'actors' ? actorsReturnPage : 'home';
        currentPage.value = previousPage;
        restoreScrollPosition(previousPage);
      }
    }
    // --- Media details page shortcuts ---
    if (currentPage.value === 'details' && selectedMedia.value && !isInput) {
      const mediaId = selectedMedia.value.id;
      const mediaType = selectedMedia.value.media_type;
      // Enter: Toggle watchlist
      if (event.key === 'Enter') {
        if (watchlistMediaIds.value.has(mediaId)) {
          removeFromWatchlist(mediaId, mediaType);
        } else {
          addToWatchlist(mediaId, mediaType);
        }
      }
      // Delete/Shift+Delete: Remove from watchlist or favorites
      if (event.key === 'Delete') {
        if (watchlistMediaIds.value.has(mediaId)) {
          removeFromWatchlist(mediaId, mediaType);
        } else if (favoriteMediaIds.value.has(mediaId)) {
          toggleFavorite(mediaId, mediaType);
        }
      }
    }
  };
  // When selected media or available user lists change, refresh full membership check (not just preview slice)
  watch(
    [selectedMedia, () => userLists.value.length],
    () => {
      refreshCurrentMediaListMembership();
    },
    { immediate: false }
  );
  // Changes received from another device over Wi-Fi: reload what is on screen
  let unlistenSync: UnlistenFn | null = null;
  let syncReloadTimer: ReturnType<typeof setTimeout> | null = null;
  const reloadAfterSync = async () => {
    try {
      await loadDashboard();
      await loadUpcomingEpisodes();
      await loadNextEpisodesToWatch();
      await loadFavorites();
      await loadDownloaded();
      await loadLists();
      await loadStats();
      await refreshCurrentMediaListMembership();
      const media = selectedMedia.value;
      if (media && media.media_type === 'tv') {
        const watched = (await invoke('get_watched_episodes', { mediaId: media.id })) as any[];
        watchedEpisodes.value = new Set(watched.map((ep: any) => `${ep.season_number}-${ep.episode_number}`));
      }
    } catch (e) {
      console.error('Reload after sync failed:', e);
    }
  };
  onMounted(async () => {
    // Never let the sync listener block the normal page load
    listen('sync-applied', () => {
      if (syncReloadTimer) clearTimeout(syncReloadTimer);
      syncReloadTimer = setTimeout(reloadAfterSync, 300);
    })
      .then((fn) => { unlistenSync = fn; })
      .catch((e) => console.error('Sync listener unavailable:', e));
    await checkTmdbSession();
    await loadDashboard();
    await loadUpcomingEpisodes();
    await loadNextEpisodesToWatch();
    await loadUserProfile();
    await loadFavorites();
    await loadDownloaded();
    await loadLists();
    await loadStats();
    try {
      await invoke('get_upcoming_movies', { page: 1 });
    } catch (error) {
      console.error('Get upcoming movies error:', error);
    }
    // Add keyboard event listener
    window.addEventListener('keydown', handleKeyDown);
    nextTick(() => {
      attachScrollListeners();
      updateScrollToTopVisibility();
    });
    const initialCheck = setInterval(() => {
      attachScrollListeners();
      updateScrollToTopVisibility();
    }, 500);
    setTimeout(() => clearInterval(initialCheck), 5000);
  });
  onUnmounted(() => {
    if (unlistenSync) unlistenSync();
    if (syncReloadTimer) clearTimeout(syncReloadTimer);
    // Cleanup keyboard event listener
    window.removeEventListener('keydown', handleKeyDown);
    detachScrollListeners();
  });
  return {
    isTauri,
    invoke,
    logoSvg,
    logoUrl,
    tmdbSessionId,
    tmdbAccount,
    isAuthenticating,
    pendingRequestToken,
    currentPage,
    activeTab,
    route,
    selectedMedia,
    searchQuery,
    searchResults,
    searchFilter,
    searchResultsMovies,
    searchResultsTv,
    setSearchFilter,
    releasedWatchlist,
    upcomingWatchlist,
    loading,
    showTrailerModal,
    trailerKey,
    tvSeasons,
    watchedEpisodes,
    similarMedia,
    similarScrollRef,
    watchedSectionRef,
    jumpToWatched,
    mediaHistory,
    scrollPositions,
    homePageContainerRef,
    profilePageContainerRef,
    showsPageContainerRef,
    listsPageContainerRef,
    listViewPageContainerRef,
    discoverPageContainerRef,
    activeDetailsTab,
    activeShowsTab,
    trailerVideo,
    expandedSeason,
    seasonEpisodes,
    upcomingEpisodes,
    nextEpisodesToWatch,
    isLoadingNextEpisodes,
    favoriteMediaIds,
    favoriteItems,
    formatWatchDuration,
    getTimeBreakdown,
    formatNumberShort,
    formatNumberExact,
    userLists,
    selectedList,
    selectedListItems,
    listPreviewItems,
    currentMediaInListIds,
    refreshCurrentMediaListMembership,
    openAddToListModal,
    showCreateListModal,
    showRenameListModal,
    showDeleteListConfirm,
    showAddToListModal,
    showImportConfirm,
    backupStatus,
    isExporting,
    isImporting,
    showScrollToTop,
    SCROLL_TO_TOP_THRESHOLD,
    getActiveScrollContainer,
    updateScrollToTopVisibility,
    scrollToTop,
    activeScrollListeners,
    attachScrollListeners,
    detachScrollListeners,
    newListName,
    renameListName,
    listToRename,
    listToDelete,
    currentListPage,
    selectedCollection,
    openCollection,
    collectionPageContainerRef,
    stats,
    loadStats,
    favoriteShows,
    favoriteMovies,
    watchlistMediaIds,
    watchedReleased,
    unwatchedReleased,
    groupMoviesBySmartRanges,
    groupedWatchedMovies,
    groupedUnwatchedMovies,
    getMediaDate,
    showsWatchNext,
    showsHaventStarted,
    showsUpcoming,
    profileWatchedMovies,
    profileAllShows,
    getShowStatus,
    getWatchlistEntry,
    getTvTotalEpisodes,
    getTvWatchedCount,
    getTvProgressPercent,
    showsDone,
    sortedWatchNextEpisodes,
    sortedHaventStartedEpisodes,
    profileEpisodesWatched,
    userProfile,
    isEditingProfileName,
    profileNameDraft,
    avatarFileInput,
    coverFileInput,
    isWatched,
    getRandomCount,
    getReleaseYear,
    fetchTrailer,
    fetchSimilarMedia,
    scrollLeft,
    scrollRight,
    restoreScrollPosition,
    navigateToPage,
    goBack,
    openTrailer,
    openMediaDetails,
    fetchTVSeasons,
    toggleEpisode,
    toggleSeason,
    markSeasonAsWatched,
    unmarkSeasonAsWatched,
    showUnwatchConfirm,
    seasonToUnwatch,
    handleSeasonCheckClick,
    confirmUnwatchSeason,
    showResetConfirm,
    resetDatabase,
    handleExportBackup,
    handleImportBackup,
    search,
    addToWatchlist,
    removeFromWatchlist,
    markAsWatched,
    markAsToWatch,
    toggleWatchedStatus,
    loadDashboard,
    loadUpcomingEpisodes,
    loadNextEpisodesToWatch,
    getDaysUntilRelease,
    getDaysUntilEpisode,
    fetchTmdbAccountDetails,
    checkTmdbSession,
    startTmdbAuth,
    completeTmdbAuth,
    toggleTmdbFavorite,
    toggleTmdbWatchlist,
    toggleFavorite,
    isFavorite,
    loadFavorites,
    selectedMovies,
    selectedMovieIds,
    selectionStatus,
    toggleMovieSelection,
    removeSelectedMovie,
    clearMovieSelection,
    saveSelectionToFile,
    watchConfirm,
    askWatchConfirm,
    confirmWatch,
    downloadedMovies,
    toggleDownloaded,
    isDownloaded,
    selectedMediaCast,
    selectedPerson,
    personPageContainerRef,
    openPersonDetails,
    closePersonDetails,
    openGoogleSearch,
    selectedEpisode,
    openEpisodeDetails,
    closeEpisodeDetails,
    loadListPreviews,
    loadLists,
    createNewList,
    openRenameList,
    confirmRenameList,
    confirmDeleteList,
    viewList,
    addMediaToList,
    toggleMediaInList,
    mediaInListIds,
    isCurrentMediaInAnyList,
    removeMediaFromList,
    goBackToLists,
    selectedGenre,
    openGenre,
    goBackFromGenre,
    openFavoritePeople,
    goBackFromFavoritePeople,
    loadUserProfile,
    persistUserProfile,
    startEditProfileName,
    saveProfileName,
    cancelEditProfileName,
    readImageAsDataUrl,
    onAvatarSelected,
    onCoverSelected,
    handleKeyDown,
    moviesIcon,
    TMDB_IMG,
  };
}

export type AppState = ReturnType<typeof createAppState>;
const APP_STATE_KEY: InjectionKey<AppState> = Symbol('app-state');

export function provideAppState(): AppState {
  const state = createAppState();
  provide(APP_STATE_KEY, state);
  return state;
}

export function useAppState(): AppState {
  const state = inject(APP_STATE_KEY);
  if (!state) throw new Error('useAppState() called outside of App');
  return state;
}
