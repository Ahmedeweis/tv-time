// Arabic display names for TMDB genres (the stored value stays in English).
export const GENRE_AR: Record<string, string> = {
  'Action': 'أكشن',
  'Adventure': 'مغامرة',
  'Animation': 'أنيميشن',
  'Comedy': 'كوميدي',
  'Crime': 'جريمة',
  'Documentary': 'وثائقي',
  'Drama': 'دراما',
  'Family': 'عائلي',
  'Fantasy': 'فانتازيا',
  'History': 'تاريخي',
  'Horror': 'رعب',
  'Kids': 'أطفال',
  'Music': 'موسيقى',
  'Mystery': 'غموض',
  'Romance': 'رومانسي',
  'Science Fiction': 'خيال علمي',
  'Thriller': 'إثارة',
  'TV Movie': 'فيلم تلفزيوني',
  'War': 'حرب',
  'Western': 'ويسترن',
};

export const genreAr = (name: string | null | undefined) => (name ? GENRE_AR[name] ?? name : '');
