use std::collections::HashMap;
use std::time::Duration;

use tauri::State;

use crate::cache::Cache;
use crate::error::{Error, Result};
use crate::steam::{self, Artwork, SteamApp, SteamClient, SteamMatch};

pub const STEAM_APP_CACHE: &str = "steam_app_v2";
pub const STEAM_APP_MAX_AGE: Duration = Duration::from_secs(3 * 24 * 3600);
pub const STEAM_MATCH_CACHE: &str = "steam_match";
pub const STEAM_MATCH_MAX_AGE: Duration = Duration::from_secs(30 * 24 * 3600);
pub const STEAM_NO_MATCH_CACHE: &str = "steam_no_match";
pub const STEAM_NO_MATCH_MAX_AGE: Duration = Duration::from_secs(7 * 24 * 3600);
pub const ARTWORK_CACHE: &str = "steam_artwork_v2";
pub const STEAM_ARTWORK_MAX_AGE: Duration = Duration::from_secs(14 * 24 * 3600);

#[tauri::command]
pub async fn steam_app(
    steam: State<'_, SteamClient>,
    cache: State<'_, Cache>,
    app_id: u64,
) -> Result<Option<SteamApp>> {
    let key = app_id.to_string();
    if let Some(hit) = cache.get::<Option<SteamApp>>(STEAM_APP_CACHE, &key, None, STEAM_APP_MAX_AGE)
    {
        return Ok(hit);
    }
    let details = steam.app_details(app_id).await?;
    cache.put(STEAM_APP_CACHE, &key, None, &details);
    Ok(details)
}

#[tauri::command]
pub async fn steam_match(
    steam: State<'_, SteamClient>,
    cache: State<'_, Cache>,
    name: String,
) -> Result<Option<SteamMatch>> {
    let key = steam::normalize_name(&name);
    if let Some(hit) = cache.get::<SteamMatch>(STEAM_MATCH_CACHE, &key, None, STEAM_MATCH_MAX_AGE) {
        return Ok(Some(hit));
    }
    if cache
        .get::<()>(STEAM_NO_MATCH_CACHE, &key, None, STEAM_NO_MATCH_MAX_AGE)
        .is_some()
    {
        return Ok(None);
    }
    let found = steam.find(&name).await?;
    match &found {
        Some(m) => cache.put(STEAM_MATCH_CACHE, &key, None, m),
        None => cache.put(STEAM_NO_MATCH_CACHE, &key, None, &()),
    }
    Ok(found)
}

#[tauri::command]
pub async fn steam_artwork(
    steam: State<'_, SteamClient>,
    cache: State<'_, Cache>,
    app_ids: Vec<u64>,
) -> Result<HashMap<u64, Artwork>> {
    let mut found = HashMap::new();
    let mut missing = Vec::new();
    for id in app_ids {
        match cache.get::<Artwork>(ARTWORK_CACHE, &id.to_string(), None, STEAM_ARTWORK_MAX_AGE) {
            Some(art) => {
                found.insert(id, art);
            }
            None => missing.push(id),
        }
    }
    for batch in missing.chunks(steam::ARTWORK_BATCH) {
        let mut fetched = steam.artwork(batch).await?;
        for &id in batch {
            let art = fetched.remove(&id).unwrap_or_default();
            cache.put(ARTWORK_CACHE, &id.to_string(), None, &art);
            found.insert(id, art);
        }
    }
    Ok(found)
}

#[tauri::command]
pub async fn remember_steam_match(
    cache: State<'_, Cache>,
    name: String,
    found: SteamMatch,
) -> Result<()> {
    cache.put(
        STEAM_MATCH_CACHE,
        &steam::normalize_name(&name),
        None,
        &found,
    );
    Ok(())
}

#[derive(serde::Serialize)]
pub struct AddedToSteam {
    pub users: usize,
    pub added: usize,
    pub already_present: usize,
    pub steam_running: bool,
}

/// Adds `exe` to every Steam user's non-Steam shortcuts, with the matched Steam app's artwork
/// as grid art when `app_id` is given. Artwork problems don't fail the command.
#[tauri::command]
pub async fn add_to_steam(
    steam: State<'_, SteamClient>,
    cache: State<'_, Cache>,
    name: String,
    exe: String,
    app_id: Option<u64>,
) -> Result<AddedToSteam> {
    use crate::steam_shortcuts::{self as sc, Added, ShortcutError};
    use std::path::Path;

    let exe_path = Path::new(&exe);
    if exe.trim().is_empty() {
        return Err(ShortcutError::NoExecutable.into());
    }
    let start_dir = exe_path
        .parent()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default();
    let root = sc::find_steam()?;
    let users = sc::steam_users(&root)?;

    let mut result = AddedToSteam {
        users: users.len(),
        added: 0,
        already_present: 0,
        steam_running: sc::steam_running(),
    };
    let mut new_ids = Vec::new();
    for (_, dir) in &users {
        let (n, e, s) = (name.clone(), exe.clone(), start_dir.clone());
        let file = dir.join("config").join("shortcuts.vdf");
        let added = tauri::async_runtime::spawn_blocking(move || sc::add_to_file(&file, &n, &e, &s))
            .await
            .map_err(|e| Error::Steam(e.to_string()))??;
        match added {
            Added::Added { app_id } => {
                result.added += 1;
                new_ids.push((dir.clone(), app_id));
            }
            Added::AlreadyPresent => result.already_present += 1,
        }
    }

    if let (Some(app_id), false) = (app_id, new_ids.is_empty()) {
        match steam_artwork(steam.clone(), cache, vec![app_id]).await {
            Ok(mut found) => {
                let art = found.remove(&app_id).unwrap_or_default();
                for (dir, id) in &new_ids {
                    let grid = dir.join("config").join("grid");
                    let files = [
                        (art.portrait.as_deref(), format!("{id}p.jpg")),
                        (art.header.as_deref(), format!("{id}.jpg")),
                        (art.hero.as_deref(), format!("{id}_hero.jpg")),
                    ];
                    for (url, file) in files {
                        let Some(url) = url else { continue };
                        let saved = async {
                            let bytes = steam.fetch_bytes(url).await?;
                            std::fs::create_dir_all(&grid)?;
                            std::fs::write(grid.join(&file), bytes)?;
                            Ok::<(), Error>(())
                        }
                        .await;
                        if let Err(e) = saved {
                            log::warn!("couldn't save grid artwork {file}: {e}");
                        }
                    }
                }
            }
            Err(e) => log::warn!("couldn't get artwork for the Steam shortcut: {e}"),
        }
    }
    Ok(result)
}
