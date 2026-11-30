import type { Release } from "./types";

/** Joins release lists, keeping the first occurrence of each post, in order. The forum can return the same post on two pages, and a keyed list can't render duplicates. */
export function mergeReleases(...lists: Release[][]): Release[] {
  const seen = new Set<number>();
  const out: Release[] = [];
  for (const list of lists) {
    for (const release of list) {
      if (seen.has(release.post_id)) continue;
      seen.add(release.post_id);
      out.push(release);
    }
  }
  return out;
}
