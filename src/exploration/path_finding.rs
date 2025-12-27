use crate::{GameState, exploration::map};
use bevy::{
    prelude::*,
    tasks::{AsyncComputeTaskPool, Task, block_on, poll_once},
};

pub fn init(app: &mut App) {
    app.add_systems(
        Update,
        poll.run_if(in_state(GameState::Exploration))
            .run_if(resource_exists::<PathFindingTask>),
    );
}

#[derive(Resource)]
struct PathFindingTask(Task<()>);

pub fn start_path_finding_task(
    commands: &mut Commands,
    grid: &map::Grid,
    start_position: map::tile::Coordinate<map::tile::LocalSpace>,
    end_position: map::tile::Coordinate<map::tile::LocalSpace>,
) {
    let grid = grid.clone();
    commands.insert_resource(PathFindingTask(AsyncComputeTaskPool::get().spawn(
        async move {
            find_path(grid, start_position, end_position);
        },
    )));
}

fn poll(mut commands: Commands, mut task_res: ResMut<PathFindingTask>) {
    if let Some(task_result) = block_on(poll_once(&mut task_res.0)) {
        info!("Path finding task has exited");
        commands.remove_resource::<PathFindingTask>();
    }
}

fn find_path(
    grid: map::Grid,
    start_position: map::tile::Coordinate<map::tile::LocalSpace>,
    end_position: map::tile::Coordinate<map::tile::LocalSpace>,
) {
}
