# Scene files

The prelude calls orvett_scene::Scene **WorldScene** to preserve the render Scene API. See [gallery.scene.json](../crates/orvett/assets/gallery.scene.json) and run `cargo run -p orvett --example scene_roundtrip`. The graphical examples scene_loading and scene_switching show the original and a second captured composition.

Version 1 uses a JSON metadata ID and a list of objects with unique string IDs, names, an optional link and a component list. Each object may contain at most one of each registered kind. SceneLoader::default starts empty. Register ComponentKind values explicitly or use standard for Transform, Camera, Sprite, Collider, Animation and Tilemap. SceneManager::default installs the standard set. Files are limited to 4 MiB and 32,768 objects. Use trusted assets and project-scale content.

Load a WorldScene through AssetServer or SceneLoader::parse. SceneManager::switch builds a temporary World and resolves all links and assets before replacing the destination. Failure preserves that world. Successful switches and unload replace the whole world, including resources. Install app-specific resources afterwards. Collect unused assets separately. A Tilemap component is an AssetHandle<TileMap>. The first camera also initializes the active camera resource. A game advances animation players and assigns the current frame to sprites.

SceneSerializer::save writes an authored scene. Clone the descriptor for variations. SceneManager::capture reads current transforms, camera components, sprite appearance, colliders, names, links and animation speed for the original object set. It preserves authored paths and clip definitions. Newly spawned runtime objects, replacement textures, active camera resource overrides, playback cursors and game progress are outside this format. It is not a snapshot. No OS handles, pointers, GPU objects or runtime entity IDs are saved.

Meadow loads terrain and the initial camera through meadow.scene.json. Terrain object markers place the player, gems and exit. Their game-specific construction remains in the example.
