use bevy::{
    asset::AssetPath,
    prelude::*,
    tasks::{IoTaskPool, Task, block_on, poll_once},
};

use crate::save_file::SaveFile;

pub fn init(app: &mut App) {
    app.add_systems(Update, poll.run_if(resource_exists::<PlayerFetchingTask>));
}

#[derive(Resource)]
pub struct SaveFilesHandle(pub Vec<Handle<SaveFile>>);

#[derive(Resource)]
struct PlayerFetchingTask(Task<SaveFilesHandle>);

pub fn spawn_task(mut commands: Commands, asset_server: Res<AssetServer>) {
    info!("Spawning task to fetch player info");
    let asset_server = asset_server.clone();
    let task_handle = IoTaskPool::get().spawn(async move {
        info!("Fetching player info");
        // find all file that end in "_character.ron"
        let handles = glob::glob("assets/*_character.ron")
            .expect("Failed to read glob pattern")
            .filter_map(Result::ok)
            .filter_map(|path| {
                let file_name = path.file_name().unwrap().to_str().unwrap();
                Some(asset_server.load::<SaveFile>(AssetPath::parse(file_name)))
            })
            .collect::<Vec<_>>();
        // Wait for all of them to be loaded
        for handle in &handles {
            if let Err(_) = asset_server.wait_for_asset::<SaveFile>(handle).await {
                error!("Failed to load save file: {}", handle.id());
            }
        }
        // Only keep handles that have successfully loaded
        SaveFilesHandle(
            handles
                .iter()
                .filter_map(|h| {
                    if asset_server.load_state(h.id()).is_loaded() {
                        Some(h.clone())
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>(),
        )
    });
    commands.insert_resource(PlayerFetchingTask(task_handle));
    commands.remove_resource::<SaveFilesHandle>();
}

fn poll(mut commands: Commands, mut task_res: ResMut<PlayerFetchingTask>) {
    if let Some(save_files) = block_on(poll_once(&mut task_res.0)) {
        info!("Done fetching player info");
        commands.insert_resource(save_files);
        commands.remove_resource::<PlayerFetchingTask>();
    }
}
