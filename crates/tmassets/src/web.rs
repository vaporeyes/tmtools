// ABOUTME: Fetches an asset export hosted next to the web page, under api/ on the page's own server, so the browser
// ABOUTME: version draws with game assets without any setup. Browser builds only.

use crate::{AssetStore, GAME};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;

/// Fetches an API file, such as mesh/{id}, from api/ next to the page; None when the server doesn't have it
pub async fn fetch_file(relative: &str) -> Result<Option<Vec<u8>>, String> {
    let failed = |e: wasm_bindgen::JsValue| format!("Fetching api/{relative} failed: {e:?}");
    let window = web_sys::window().ok_or("There is no browser window to fetch with")?;
    let response: web_sys::Response = JsFuture::from(window.fetch_with_str(&format!("api/{relative}"))).await.map_err(failed)?.dyn_into().map_err(failed)?;
    if response.status() == 404 {
        return Ok(None);
    }
    if !response.ok() {
        return Err(format!("Fetching api/{relative} failed: HTTP {}", response.status()));
    }
    let buffer = JsFuture::from(response.array_buffer().map_err(failed)?).await.map_err(failed)?;
    Ok(Some(js_sys::Uint8Array::new(&buffer).to_vec()))
}

impl AssetStore {
    /// The export hosted next to the page with all of its JSON data fetched, or None when the site has no export.
    /// Meshes and textures are fetched later, as scenes ask for them.
    pub async fn open_hosted() -> Result<Option<AssetStore>, String> {
        let collections = format!("collections/{GAME}");
        let Some(bytes) = fetch_file(&collections).await? else { return Ok(None) };
        let store = AssetStore::fetched();
        store.add_file(collections, Some(bytes));
        let names: Vec<String> = store.collections().map_err(|e| e.to_string())?.iter().map(|c| c.name.clone()).collect();
        let mut paths = vec![format!("materials/{GAME}"), format!("vehicles/{GAME}")];
        for name in names {
            paths.push(format!("blocks/{GAME}/{name}"));
            paths.push(format!("decorations/{GAME}/{name}"));
        }
        for path in paths {
            let bytes = fetch_file(&path).await?;
            store.add_file(path, bytes);
        }
        Ok(Some(store))
    }
}
