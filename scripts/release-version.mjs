// Version logic for .github/workflows/release.yml.
//   node scripts/release-version.mjs next <bump> [manual]   -> prints the new version
//   node scripts/release-version.mjs apply <version>        -> rewrites the five version spots
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const SEMVER = /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/;

export function parseVersion(v) {
  const m = SEMVER.exec(String(v ?? "").trim());
  if (!m) throw new Error(`"${v}" is not a valid X.Y.Z version`);
  return [Number(m[1]), Number(m[2]), Number(m[3])];
}

export function compareVersions(a, b) {
  const pa = parseVersion(a);
  const pb = parseVersion(b);
  for (let i = 0; i < 3; i++) if (pa[i] !== pb[i]) return pa[i] < pb[i] ? -1 : 1;
  return 0;
}

export function nextVersion(current, bump, manual) {
  const [maj, min, pat] = parseVersion(current);
  if (manual !== undefined && manual !== null && String(manual).trim() !== "") {
    const v = String(manual).trim().replace(/^v/, "");
    parseVersion(v);
    if (compareVersions(v, current) <= 0) {
      throw new Error(`version ${v} must be greater than the current version ${current}`);
    }
    return v;
  }
  switch (bump) {
    case "major": return `${maj + 1}.0.0`;
    case "minor": return `${maj}.${min + 1}.0`;
    case "patch": return `${maj}.${min}.${pat + 1}`;
    default: throw new Error(`bump must be major, minor or patch, got "${bump}"`);
  }
}

function edit(file, fn) {
  const before = readFileSync(file, "utf8");
  const after = fn(before);
  if (after === before) throw new Error(`no version change made in ${file}`);
  writeFileSync(file, after);
}

function replaceOnce(text, re, repl, what) {
  if (!re.test(text)) throw new Error(`could not find ${what}`);
  return text.replace(re, repl);
}

export function applyVersion(root, version) {
  parseVersion(version);
  edit(join(root, "package.json"), (t) =>
    replaceOnce(t, /^(\s*"version":\s*")[^"]+(")/m, `$1${version}$2`, "package.json version"));
  edit(join(root, "package-lock.json"), (t) => {
    t = replaceOnce(t, /^(\s*"version":\s*")[^"]+(")/m, `$1${version}$2`, "lock top-level version");
    return replaceOnce(t, /("packages":\s*\{\s*"":\s*\{\s*"name":\s*"rimuru",\s*"version":\s*")[^"]+(")/,
      `$1${version}$2`, 'lock packages[""] version');
  });
  edit(join(root, "src-tauri/tauri.conf.json"), (t) =>
    replaceOnce(t, /^(\s*"version":\s*")[^"]+(")/m, `$1${version}$2`, "tauri.conf.json version"));
  edit(join(root, "src-tauri/Cargo.toml"), (t) =>
    replaceOnce(t, /(\[package\][^[]*?\nversion\s*=\s*")[^"]+(")/, `$1${version}$2`, "Cargo.toml version"));
  edit(join(root, "src-tauri/Cargo.lock"), (t) =>
    replaceOnce(t, /(\[\[package\]\]\r?\nname = "rimuru"\r?\nversion = ")[^"]+(")/, `$1${version}$2`, "Cargo.lock rimuru entry"));
}

export function currentVersion(root) {
  return JSON.parse(readFileSync(join(root, "package.json"), "utf8")).version;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [cmd, a, b] = process.argv.slice(2);
  try {
    if (cmd === "next") console.log(nextVersion(currentVersion("."), a, b));
    else if (cmd === "apply") applyVersion(".", a);
    else throw new Error("usage: release-version.mjs next <bump> [manual] | apply <version>");
  } catch (e) {
    console.error(`::error::${e.message}`);
    process.exit(1);
  }
}
