import { describe, expect, it } from "vitest";

import { mergeReleases } from "./releases";
import type { Release } from "./types";

const r = (post_id: number) => ({ post_id }) as Release;
const ids = (l: Release[]) => l.map((x) => x.post_id);

describe("mergeReleases", () => {
  it("keeps order when nothing repeats", () => {
    expect(ids(mergeReleases([r(1), r(2)], [r(3)]))).toEqual([1, 2, 3]);
  });
  it("drops a post repeated across lists, keeping the first", () => {
    expect(ids(mergeReleases([r(1), r(2)], [r(2), r(3)]))).toEqual([1, 2, 3]);
  });
  it("drops a post repeated within one list", () => {
    expect(ids(mergeReleases([r(1), r(1), r(2)]))).toEqual([1, 2]);
  });
});
