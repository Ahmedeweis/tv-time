// An actor's movies and shows as shown on their page, shared by PersonView
// and the "new since reviewed" check of the Actors list.

// TMDB genres for News, Reality and Talk: mostly the actor appearing as themselves
const HIDDEN_TV_GENRES = new Set([10763, 10764, 10767]);

export const creditDate = (credit: any): string => credit.release_date || credit.first_air_date || '';
export const creditKey = (credit: any): string => `${credit.media_type}-${credit.id}`;

// Newest first, titles without a date last (the empty string sorts lowest).
// The same title can appear once per role, so keep only the first.
export function visibleCredits(person: any): { movies: any[]; shows: any[] } {
  const seen = new Set<string>();
  const credits = ((person?.combined_credits?.cast ?? []) as any[])
    .filter((credit) => {
      const key = creditKey(credit);
      if (seen.has(key) || !credit.poster_path) return false;
      seen.add(key);
      return true;
    })
    .sort((a, b) => creditDate(b).localeCompare(creditDate(a)));
  return {
    movies: credits.filter((credit) => credit.media_type === 'movie'),
    shows: credits.filter((credit) =>
      credit.media_type === 'tv' && !(credit.genre_ids ?? []).some((id: number) => HIDDEN_TV_GENRES.has(id))
    ),
  };
}

// Every title TMDB lists for the actor, hidden ones included, so a title that only
// later gets a poster does not count as new.
export const allCreditKeys = (person: any): string[] =>
  [...new Set(((person?.combined_credits?.cast ?? []) as any[]).map(creditKey))];

// Titles shown on the page that were not there when the actor was reviewed
export function newCredits(person: any, reviewedKeys: string[]): any[] {
  const reviewed = new Set(reviewedKeys);
  const { movies, shows } = visibleCredits(person);
  return [...movies, ...shows].filter((credit) => !reviewed.has(creditKey(credit)));
}
