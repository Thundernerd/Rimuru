<script lang="ts">
  import { api, errorMessage } from "./api";
  import LinkButton from "./LinkButton.svelte";
  import SlimeLogo from "./SlimeLogo.svelte";
  import { clearForumPages } from "./forum";
  import { refresh, runRefresh } from "./refresh.svelte";
  import { refreshSession, session } from "./session.svelte";
  import { chooseExtractDir, extractDownload, extraction } from "./extract.svelte";
  import { settings, updateSettings } from "./settings.svelte";

  const INTERVALS = [5, 10, 15, 30, 60];
  const BROWSERS = ["Safari", "Google Chrome", "Firefox", "Brave Browser", "Microsoft Edge", "Arc", "Vivaldi", "Opera"];

  let browser = $state(settings.value.link_browser ?? "");
  let cacheMessage = $state<string | null>(null);
  let signOutArmed = $state(false);
  let accountMessage = $state<string | null>(null);
  let extractMessage = $state<string | null>(null);
  let logPath = $state<string | null>(null);
  let logMessage = $state<string | null>(null);

  api.logDir().then((p) => (logPath = p)).catch(() => {});

  async function openLogDir() {
    try {
      await api.openLogDir();
      logMessage = null;
    } catch (e) {
      logMessage = `Couldn't open the log folder: ${errorMessage(e)}`;
    }
  }

  async function chooseDir() {
    try {
      await chooseExtractDir();
    } catch (e) {
      extractMessage = `Couldn't choose a folder: ${errorMessage(e)}`;
    }
  }

  async function extract() {
    try {
      extractMessage = (await extractDownload()) ?? extractMessage;
    } catch (e) {
      extractMessage = `Couldn't extract: ${errorMessage(e)}`;
    }
  }

  const username = $derived(session.current?.state === "logged_in" ? session.current.username : null);
  const lastCheck = $derived(refresh.lastRun ? new Date(refresh.lastRun).toLocaleTimeString() : null);

  async function clearCache() {
    try {
      const removed = await api.clearCache();
      clearForumPages();
      cacheMessage = `Removed ${removed} cached ${removed === 1 ? "item" : "items"}.`;
    } catch (e) {
      cacheMessage = `Couldn't clear the cache: ${errorMessage(e)}`;
    }
  }

  async function signOut() {
    if (!signOutArmed) {
      signOutArmed = true;
      return;
    }
    signOutArmed = false;
    try {
      await api.signOut();
      clearForumPages();
      accountMessage = "Signed out.";
      await refreshSession();
    } catch (e) {
      accountMessage = `Couldn't sign out: ${errorMessage(e)}`;
    }
  }
</script>

<div class="settings">
  <h1>Settings</h1>

  <section class="card">
    <h2>Links</h2>
    <label class="row">
      <span class="label">
        Open links with
        <small>An app name, e.g. Firefox. Leave empty for your default browser.</small>
      </span>
      <input
        list="browsers"
        placeholder="Default browser"
        bind:value={browser}
        onchange={() => updateSettings({ link_browser: browser.trim() || null })}
      />
      <datalist id="browsers">
        {#each BROWSERS as name (name)}<option value={name}></option>{/each}
      </datalist>
    </label>
  </section>

  <section class="card">
    <h2>Downloads</h2>
    <div class="row">
      <span class="label">
        Extract to
        <small class="path">{settings.value.extract_dir ?? "Not set. Archives are extracted into a folder named after them here."}</small>
      </span>
      <button type="button" onclick={chooseDir}>{settings.value.extract_dir ? "Change…" : "Choose…"}</button>
    </div>
    <div class="row">
      <span class="label">
        Extract a download
        <small>Pick a downloaded zip, rar, 7z, tar or gz archive. Protected archives are opened with the password cs.rin.ru. Installers and disc images aren't extracted.</small>
      </span>
      <button type="button" onclick={extract} disabled={extraction.running}>
        {extraction.running ? "Extracting…" : "Extract…"}
      </button>
    </div>
    {#if extractMessage}<p class="note">{extractMessage}</p>{/if}
    <label class="row">
      <span class="label">
        Send other links to JDownloader
        <small>
          Links that only work in a browser (a wait, captcha or login) go to a running
          JDownloader 2 (jdownloader.org) instead, saved to the folder above. In JDownloader,
          open Settings → Advanced Settings, turn on <code>RemoteAPI.deprecatedapienabled</code> and restart it, so Rimuru can
          follow progress. Without that, the link is only handed over through Click'n'Load. Rimuru doesn't install JDownloader.
        </small>
        <LinkButton url="https://jdownloader.org/" label="Get JDownloader" />
      </span>
      <input
        type="checkbox"
        checked={settings.value.jdownloader}
        onchange={(e) => updateSettings({ jdownloader: e.currentTarget.checked })}
      />
    </label>
    <label class="row">
      <span class="label">
        JDownloader port
        <small>The port of JDownloader's local API. The default is 3128.</small>
      </span>
      <input
        type="number"
        min="1"
        max="65535"
        value={settings.value.jdownloader_port}
        disabled={!settings.value.jdownloader}
        onchange={(e) => {
          const port = Math.round(Number(e.currentTarget.value));
          if (port >= 1 && port <= 65535) updateSettings({ jdownloader_port: port });
          else e.currentTarget.value = String(settings.value.jdownloader_port);
        }}
      />
    </label>
  </section>

  <section class="card">
    <h2>Updates</h2>
    <label class="row">
      <span class="label">
        Check the forum every
        <small>Refreshes new replies, followed games and their releases in the background.</small>
      </span>
      <select
        value={settings.value.refresh_minutes}
        onchange={(e) => updateSettings({ refresh_minutes: Number(e.currentTarget.value) })}
      >
        {#each INTERVALS as minutes (minutes)}<option value={minutes}>{minutes} minutes</option>{/each}
      </select>
    </label>
    <label class="row">
      <span class="label">
        Notify me about new releases
        <small>A system notification when a followed game gets a new release.</small>
      </span>
      <input
        type="checkbox"
        checked={settings.value.notifications}
        onchange={(e) => updateSettings({ notifications: e.currentTarget.checked })}
      />
    </label>
    <label class="row">
      <span class="label">
        Sync follows with forum bookmarks
        <small>When signed in, following a game bookmarks its topic on your cs.rin.ru account, and topics bookmarked there are followed here.</small>
      </span>
      <input
        type="checkbox"
        checked={settings.value.sync_bookmarks}
        onchange={(e) => updateSettings({ sync_bookmarks: e.currentTarget.checked })}
      />
    </label>
    <div class="row">
      <span class="label">
        Check now
        <small>{lastCheck ? `Last checked at ${lastCheck}.` : "Not checked yet this session."}</small>
      </span>
      <button type="button" onclick={() => runRefresh()} disabled={refresh.running}>
        {refresh.running ? "Checking…" : "Check now"}
      </button>
    </div>
  </section>

  <section class="card">
    <h2>Data</h2>
    <div class="row">
      <span class="label">
        Clear cache
        <small>Forum pages and Steam details are fetched again. Followed games, visits and releases you have are kept.</small>
      </span>
      <button type="button" onclick={clearCache}>Clear cache</button>
    </div>
    {#if cacheMessage}<p class="note">{cacheMessage}</p>{/if}
    <div class="row">
      <span class="label">
        Logs
        <small class="path">{logPath ?? "…"}</small>
      </span>
      <button type="button" onclick={openLogDir}>Open log folder</button>
    </div>
    {#if logMessage}<p class="note">{logMessage}</p>{/if}
  </section>

  <section class="card">
    <h2>Account</h2>
    <div class="row">
      <span class="label">
        {username ? `Signed in as ${username}` : session.current?.state === "logged_out" ? "Not signed in" : "Checking…"}
        <small>Signing out clears the forum window's cookies and session.</small>
      </span>
      <button type="button" class:armed={signOutArmed} onclick={signOut} onblur={() => (signOutArmed = false)}>
        {signOutArmed ? "Click again to sign out" : "Sign out"}
      </button>
    </div>
    {#if accountMessage}<p class="note">{accountMessage}</p>{/if}
  </section>

  <section class="card">
    <h2>Developer</h2>
    <label class="row">
      <span class="label">
        Show developer tools
        <small>"Save HTML" buttons for saving forum pages as parser test fixtures.</small>
      </span>
      <input
        type="checkbox"
        checked={settings.value.dev_tools}
        onchange={(e) => updateSettings({ dev_tools: e.currentTarget.checked })}
      />
    </label>
  </section>
  <section class="card">
    <h2>About</h2>
    <div class="row">
      <span class="label about">
        <SlimeLogo size={34} />
        <span class="label">
          Rimuru
          <small>
            App icon and logo: “Vector Slime” by mailbun (mailbun@systemli.org), licensed under CC-BY 4.0, with a
            background added.
          </small>
        </span>
      </span>
      <span class="links">
        <LinkButton url="https://opengameart.org/content/vector-slime" label="Original artwork" />
        <LinkButton url="https://creativecommons.org/licenses/by/4.0/" label="CC-BY 4.0" />
      </span>
    </div>
  </section>
</div>

<style>
  .settings {
    display: grid;
    gap: 16px;
    max-width: 760px;
  }
  h1 {
    margin: 0 0 4px;
    font-size: 24px;
  }
  .card {
    padding: 6px 18px;
    border: 1px solid var(--border);
    border-radius: 12px;
    background: var(--surface);
  }
  h2 {
    margin: 12px 0 4px;
    font-size: 12px;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--muted);
  }
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 20px;
    padding: 12px 0;
    border-top: 1px solid var(--border);
  }
  h2 + .row {
    border-top: none;
  }
  .label {
    display: grid;
    gap: 3px;
  }
  small {
    font-size: 12px;
    color: var(--muted);
  }
  input:not([type="checkbox"]),
  select {
    width: 220px;
    font: inherit;
    font-size: 13px;
    padding: 6px 10px;
    border: 1px solid var(--border);
    border-radius: 8px;
    background: var(--bg);
    color: var(--text);
  }
  input[type="checkbox"] {
    width: 18px;
    height: 18px;
    accent-color: var(--accent);
  }
  .label.about {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .links {
    display: flex;
    gap: 6px;
    flex-shrink: 0;
  }
  small.path {
    word-break: break-all;
  }
  .note {
    margin: 0 0 12px;
    word-break: break-word;
    font-size: 13px;
    color: var(--muted);
  }
  button.armed {
    border-color: var(--warn);
    color: var(--warn);
  }
</style>
