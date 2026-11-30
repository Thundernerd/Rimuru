import { open } from "@tauri-apps/plugin-dialog";

import { api, errorMessage } from "./api";
import { matches } from "./cardArt.svelte";
import { baseName, steamAddedMessage, type DownloadEntry } from "./download";
import { setStatus } from "./status.svelte";

/** Parent folder of a path, either separator. */
function folderOf(path: string): string {
  return path.replace(/[\\/][^\\/]*$/, "");
}

/**
 * Asks which executable starts the game, then adds it to Steam as a non-Steam shortcut.
 * Does nothing when the user cancels the dialog.
 */
export async function addToSteam(entry: DownloadEntry): Promise<void> {
  const exe = await open({
    title: "Choose the game's executable",
    defaultPath: entry.extracted ?? (entry.path ? folderOf(entry.path) : undefined),
    filters: [{ name: "Programs", extensions: ["exe", "sh", "x86_64", "AppImage", "app"] }],
  });
  if (typeof exe !== "string") return;
  const name = entry.topic?.name ?? baseName(exe).replace(/\.[^.]+$/, "");
  const appId = (entry.topic && matches.get(entry.topic.name)) ?? null;
  try {
    setStatus(steamAddedMessage(name, await api.addToSteam(name, exe, appId)));
  } catch (e) {
    setStatus(`Couldn't add ${name} to Steam: ${errorMessage(e)}`);
  }
}
