// ABOUTME: Builds a map's scene and the cars' meshes, decoding every texture they use: on a background thread on the
// ABOUTME: desktop, and in browsers in rounds that fetch the files each pass lacked. The result is uploaded to the GPU.

use crate::gpu::MipChain;
use std::collections::HashMap;
use std::sync::mpsc::{channel, Receiver};
#[cfg(not(target_arch = "wasm32"))]
use std::sync::mpsc::TryRecvError;
use std::sync::Arc;
use tmassets::material::MaterialSpec;
use tmassets::{AssetStore, Vehicle};
use tmreplay::ReplayMap;
use tmscene::scene::{build_map, vehicle_model, MapScene, Surface};
use tmscene::vehicle::VehicleModel;

pub struct LoadedScene {
    /// Which map and vehicles this is, so it is built once per map
    pub key: String,
    pub map: Option<MapScene>,
    pub vehicles: HashMap<String, Arc<VehicleModel>>,
    pub vehicle_info: HashMap<String, Vehicle>,
    /// Textures flipped and mipmapped here, so the upload only copies them
    pub textures: HashMap<String, Arc<MipChain>>,
    /// Why the map couldn't be built, when it couldn't
    pub error: Option<String>,
}

#[cfg(not(target_arch = "wasm32"))]
pub struct SceneLoad {
    pub key: String,
    receiver: Receiver<LoadedScene>,
}

/// Browsers have no threads: each poll with no fetches outstanding builds the scene from the files fetched so far,
/// then fetches every file that pass asked for and lacked. A pass that lacked nothing is the result.
#[cfg(target_arch = "wasm32")]
pub struct SceneLoad {
    pub key: String,
    store: Arc<AssetStore>,
    map: ReplayMap,
    vehicles: Vec<String>,
    /// Each finished fetch reports here, with an error when it failed
    fetched: Receiver<Result<(), String>>,
    fetch_done: std::sync::mpsc::Sender<Result<(), String>>,
    outstanding: std::cell::Cell<usize>,
}

/// Identifies a map and set of vehicles; another run on the same map reuses the scene
pub fn scene_key(map: &ReplayMap, vehicles: &[String]) -> String {
    let blocks = map.blocks.as_ref().map_or(0, Vec::len);
    format!("{}|{}|{}|{}|{}", map.uid.as_deref().unwrap_or(""), map.collection.as_deref().unwrap_or(""), map.decoration.as_deref().unwrap_or(""), blocks, vehicles.join(","))
}

#[cfg(not(target_arch = "wasm32"))]
impl SceneLoad {
    pub fn start(store: Arc<AssetStore>, map: ReplayMap, vehicles: Vec<String>) -> Self {
        let key = scene_key(&map, &vehicles);
        let (sender, receiver) = channel();
        let thread_key = key.clone();
        std::thread::spawn(move || {
            // The receiver may be gone if another map was opened meanwhile; nothing to do then
            let _ = sender.send(load(&store, &map, &vehicles, thread_key));
        });
        Self { key, receiver }
    }

    /// The finished scene, once; None while it is still loading, and an error when the loader died without one
    pub fn poll(&self) -> Option<Result<LoadedScene, String>> {
        match self.receiver.try_recv() {
            Ok(scene) => Some(Ok(scene)),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err("Loading the map with game assets failed; the export may hold a damaged mesh or texture.".to_owned())),
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl SceneLoad {
    pub fn start(store: Arc<AssetStore>, map: ReplayMap, vehicles: Vec<String>) -> Self {
        let key = scene_key(&map, &vehicles);
        let (fetch_done, fetched) = channel();
        Self { key, store, map, vehicles, fetched, fetch_done, outstanding: std::cell::Cell::new(0) }
    }

    /// The finished scene, once; None while files are still being fetched, and an error when a fetch failed
    pub fn poll(&self) -> Option<Result<LoadedScene, String>> {
        while let Ok(result) = self.fetched.try_recv() {
            if let Err(e) = result {
                return Some(Err(e));
            }
            self.outstanding.set(self.outstanding.get() - 1);
        }
        if self.outstanding.get() > 0 {
            return None;
        }
        let scene = load(&self.store, &self.map, &self.vehicles, self.key.clone());
        let wanted = self.store.take_wanted();
        if wanted.is_empty() {
            return Some(Ok(scene));
        }
        self.outstanding.set(wanted.len());
        for path in wanted {
            let (store, sender) = (self.store.clone(), self.fetch_done.clone());
            wasm_bindgen_futures::spawn_local(async move {
                let result = tmassets::web::fetch_file(&path).await.map(|bytes| store.add_file(path, bytes));
                // The receiver is gone if another map was opened meanwhile; the file is still kept for later
                let _ = sender.send(result);
            });
        }
        None
    }
}

fn load(store: &AssetStore, map: &ReplayMap, vehicles: &[String], key: String) -> LoadedScene {
    let (map_scene, mut error) = match build_map(store, map) {
        Ok(Some(scene)) => (Some(scene), None),
        // A ghost file names no map at all
        Ok(None) if map.uid.is_none() => (None, Some("This file has no map, so only the run is shown.".to_owned())),
        Ok(None) => (None, Some("This replay's map couldn't be read, so only the run is shown.".to_owned())),
        Err(e) => (None, Some(format!("The map couldn't be built: {e}"))),
    };

    let mut vehicle_meshes = HashMap::new();
    for name in vehicles {
        match vehicle_model(store, name) {
            Ok(Some(model)) => {
                vehicle_meshes.insert(name.clone(), Arc::new(model));
            }
            Ok(None) => error = error.or(Some(format!("The asset export has no mesh for {name}"))),
            Err(e) => error = error.or(Some(e)),
        }
    }
    let vehicle_info = store.vehicles().map(|list| list.iter().map(|v| (v.name.clone(), v.clone())).collect()).unwrap_or_default();

    // Decode every texture here, off the UI thread; uploads then only copy pixels
    let mut decoded = HashMap::new();
    let parts = map_scene.iter().flat_map(|m| m.parts.iter()).chain(vehicle_meshes.values().flat_map(|v| v.parts.iter()));
    for part in parts {
        if let Surface::Textured(MaterialSpec::Textured { textures: slots, .. }) = &part.surface {
            for path in [&slots.diffuse, &slots.normal, &slots.specular, &slots.blend2, &slots.blend_intensity, &slots.blend3].into_iter().flatten() {
                if !decoded.contains_key(path) {
                    if let Ok(Some(t)) = store.texture(path) {
                        decoded.insert(path.clone(), t);
                    }
                }
            }
        }
    }
    // A browser pass still waiting on files is built again once they arrive, so only the last pass mipmaps
    let textures = if store.is_waiting() { HashMap::new() } else { decoded.into_iter().map(|(path, t)| (path, Arc::new(MipChain::new(&t)))).collect() };

    LoadedScene { key, map: map_scene, vehicles: vehicle_meshes, vehicle_info, textures, error }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn a_loader_that_dies_reports_an_error() {
        let (sender, receiver) = channel();
        let load = SceneLoad { key: "map".into(), receiver };
        assert!(load.poll().is_none());
        drop(sender);
        assert!(matches!(load.poll(), Some(Err(_))));
    }
}
