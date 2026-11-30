import { describe, expect, it } from "vitest";
import { cpSync, mkdtempSync, readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
// @ts-expect-error plain JS module
import { nextVersion, applyVersion, currentVersion } from "./release-version.mjs";

describe("nextVersion", () => {
  it("bumps patch, minor, major", () => {
    expect(nextVersion("0.1.0", "patch")).toBe("0.1.1");
    expect(nextVersion("0.1.9", "minor")).toBe("0.2.0");
    expect(nextVersion("1.2.3", "major")).toBe("2.0.0");
  });
  it("prefers a manual version over bump", () => {
    expect(nextVersion("0.1.0", "patch", "1.2.3")).toBe("1.2.3");
    expect(nextVersion("0.1.0", "patch", "v0.3.0")).toBe("0.3.0");
    expect(nextVersion("0.1.0", "major", "  ")).toBe("1.0.0");
  });
  it("rejects invalid, equal and lower manual versions", () => {
    expect(() => nextVersion("0.1.0", "patch", "1.2")).toThrow(/valid/);
    expect(() => nextVersion("0.1.0", "patch", "1.2.3-rc.1")).toThrow(/valid/);
    expect(() => nextVersion("0.1.0", "patch", "0.1.0")).toThrow(/greater/);
    expect(() => nextVersion("1.0.0", "patch", "0.9.9")).toThrow(/greater/);
  });
  it("compares numerically", () => {
    expect(nextVersion("0.9.0", "patch", "0.10.0")).toBe("0.10.0");
  });
  it("rejects an unknown bump", () => {
    expect(() => nextVersion("0.1.0", "huge")).toThrow(/bump/);
  });
});

describe("applyVersion", () => {
  it("rewrites all five version spots and nothing else", () => {
    const dir = mkdtempSync(join(tmpdir(), "rel-"));
    mkdirSync(join(dir, "src-tauri"));
    const files = ["package.json", "package-lock.json", "src-tauri/tauri.conf.json", "src-tauri/Cargo.toml", "src-tauri/Cargo.lock"];
    for (const f of files) cpSync(f, join(dir, f));
    const old = currentVersion(dir);
    applyVersion(dir, "9.8.7");
    expect(currentVersion(dir)).toBe("9.8.7");
    const lock = JSON.parse(readFileSync(join(dir, "package-lock.json"), "utf8"));
    expect(lock.version).toBe("9.8.7");
    expect(lock.packages[""].version).toBe("9.8.7");
    expect(JSON.parse(readFileSync(join(dir, "src-tauri/tauri.conf.json"), "utf8")).version).toBe("9.8.7");
    expect(readFileSync(join(dir, "src-tauri/Cargo.toml"), "utf8")).toMatch(/\[package\]\nname = "rimuru"\nversion = "9.8.7"/);
    expect(readFileSync(join(dir, "src-tauri/Cargo.lock"), "utf8")).toMatch(/name = "rimuru"\nversion = "9.8.7"/);
    for (const f of files) {
      const a = readFileSync(f, "utf8").split("\n");
      const b = readFileSync(join(dir, f), "utf8").split("\n");
      expect(b.length).toBe(a.length);
      expect(a.filter((l, i) => l !== b[i]).length).toBeLessThanOrEqual(2);
    }
    expect(old).toBeTruthy();
  });

  it("handles CRLF line endings (Windows checkouts) and keeps them", () => {
    const dir = mkdtempSync(join(tmpdir(), "rel-crlf-"));
    mkdirSync(join(dir, "src-tauri"));
    const files = ["package.json", "package-lock.json", "src-tauri/tauri.conf.json", "src-tauri/Cargo.toml", "src-tauri/Cargo.lock"];
    for (const f of files) {
      writeFileSync(join(dir, f), readFileSync(f, "utf8").replace(/\r?\n/g, "\r\n"));
    }
    applyVersion(dir, "9.8.7");
    expect(currentVersion(dir)).toBe("9.8.7");
    const lock = readFileSync(join(dir, "src-tauri/Cargo.lock"), "utf8");
    expect(lock).toMatch(/name = "rimuru"\r\nversion = "9.8.7"/);
    expect(lock.replace(/\r\n/g, "")).not.toContain("\n");
  });
});
