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

/** The version / build / size facts of a release card, without repeats: a keyed list can't render duplicates. */
export function releaseFacts(release: Release): string[] {
  const build = release.build ? String(release.build) : "";
  let version = release.version?.trim() ?? "";
  const m = /^b(?:uild)?\s*:?\s*(\d+)$/i.exec(version);
  if (m && m[1] === build) version = "";
  const facts = [
    version && (/^v?\d+(\.\d+)+/i.test(version) ? `v${version.replace(/^v/i, "")}` : version),
    build && `Build ${build}`,
    release.size,
  ].filter((f): f is string => !!f);
  return [...new Set(facts)];
}
