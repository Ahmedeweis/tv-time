// Base URL for TMDB images, served through the Rust `tmdbimg` protocol.
// The backend caches each image in database/images/ so it also works offline.
// Windows (WebView2) exposes custom protocols as http://<scheme>.localhost/
// Android's WebView uses the same http://<scheme>.localhost/ form.
export const TMDB_IMG = /Windows|Android/.test(navigator.userAgent)
  ? 'http://tmdbimg.localhost/'
  : 'tmdbimg://localhost/';
