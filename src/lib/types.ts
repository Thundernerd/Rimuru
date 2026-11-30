export type Session = { state: "logged_in"; username: string | null } | { state: "logged_out" };

export type Pagination = {
  start: number;
  next_start: number | null;
  previous_start: number | null;
  last_start: number;
  page: number | null;
  total_pages: number | null;
};

export type TopicKind = "global_announcement" | "announcement" | "sticky" | "normal";

export type TopicSummary = {
  id: number;
  kind: TopicKind;
  title: string;
  name: string;
  prefixes: string[];
  labels: string[];
  url: string;
  author: string | null;
  created: string | null;
  replies: number | null;
  views: number | null;
  last_post_at: string | null;
  last_poster: string | null;
};

export type ForumSection = { id: number; name: string; depth: number };

export type ForumPage = {
  forum_id: number;
  title: string | null;
  topics: TopicSummary[];
  pagination: Pagination;
  sections: ForumSection[];
};

export type Listing = { topics: TopicSummary[]; pagination: Pagination; total_matches?: number | null };

export type SearchPage = {
  query: string;
  topics: TopicSummary[];
  total_matches: number | null;
  pagination: Pagination;
};

export type Field = { key: string; value: string };

export type GameInfo = {
  title: string | null;
  header_image: string | null;
  store_url: string | null;
  steamdb_url: string | null;
  steam_app_id: number | null;
  genres: string[];
  developer: string | null;
  publisher: string | null;
  release_date: string | null;
  languages: string[];
  platforms: string[];
  features: string[];
  description: string | null;
  system_requirements: { label: string; items: Field[] }[];
  fields: Field[];
  images: string[];
};

export type DownloadLink = { url: string; host: string; label: string; flagged_unsafe: boolean };

export type Release = {
  post_id: number;
  author: string | null;
  posted: string | null;
  title: string | null;
  details: string[];
  version: string | null;
  build: string | null;
  size: string | null;
  tags: string[];
  links: DownloadLink[];
};

export type GameFirstPage = {
  topic_id: number;
  title: string | null;
  info: GameInfo | null;
  releases: Release[];
  total_pages: number | null;
  per_page: number | null;
  last_start: number;
};

export type Artwork = {
  portrait: string | null;
  header: string | null;
  capsule: string | null;
  hero: string | null;
};

export type AddedToSteam = {
  users: number;
  added: number;
  already_present: number;
  steam_running: boolean;
};

export type SteamMatch = { app_id: number; name: string; capsule_image: string | null };

export type SteamApp = {
  app_id: number;
  name: string;
  store_url: string;
  header_image: string | null;
  capsule_image: string | null;
  short_description: string | null;
  developers: string[];
  publishers: string[];
  release_date: string | null;
  coming_soon: boolean;
  platforms: string[];
  genres: string[];
  categories: string[];
  languages: string[];
  screenshots: { thumbnail: string; full: string }[];
  is_free: boolean;
  price: string | null;
  metacritic: number | null;
  website: string | null;
  movies: Movie[];
};

export type Movie = { name: string; thumbnail: string | null; hls: string | null; mp4: string | null };

export type Visit = {
  replies: number | null;
  release_ids: number[];
  visited_at: number;
  topic: TopicSummary | null;
};

export type CommandError = { kind: string; message: string };

/** How far an in-app download is; `total` is null when the host doesn't say the size. */
export type DownloadProgress = { received: number; total: number | null };

export type Follow = { topic: TopicSummary; followed_at: number };

export type Owned = {
  topic_id: number;
  post_id: number;
  build: string | null;
  version: string | null;
  title: string | null;
  marked_at: number;
};

export type Settings = {
  link_browser: string | null;
  refresh_minutes: number;
  notifications: boolean;
  dev_tools: boolean;
  sync_bookmarks: boolean;
  extract_dir: string | null;
  jdownloader: boolean;
  jdownloader_port: number;
};

/** What `send_to_jdownloader` came to: the file's path, or that JDownloader only took the link. */
export type JdOutcome = { path: string } | { handedOff: true };
