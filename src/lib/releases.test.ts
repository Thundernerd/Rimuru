import { describe, expect, it } from "vitest";

import { mergeReleases, releaseFacts } from "./releases";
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

describe("releaseFacts", () => {
  const f = (x: Partial<Release>) => releaseFacts(x as Release);
  it("shows a build once when the version only repeats it", () => {
    expect(f({ version: "Build 26269914", build: "26269914" })).toEqual(["Build 26269914"]);
    expect(f({ version: "B 26269914", build: "26269914" })).toEqual(["Build 26269914"]);
  });
  it("keeps a normal version, build and size", () => {
    expect(f({ version: "1.0.0.6", build: "123456", size: "1 GB" })).toEqual(["v1.0.0.6", "Build 123456", "1 GB"]);
  });
  it("collapses repeated strings", () => {
    expect(f({ version: "Hotfix", build: null, size: "Hotfix" })).toEqual(["Hotfix"]);
  });
});
