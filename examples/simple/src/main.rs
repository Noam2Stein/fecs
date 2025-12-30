use fecs::{
    system, Added, Commands, Component, Ecs, Entity, EntityMut, EntityRef, Param, Parameter,
    Params, Query, Removed, Res, Resource, Schedule, Systems, With, Without,
};

fn main() {
    let mut ecs = Ecs::new();
    let mut save_data = SaveData::default();

    ecs.spawn((Position { x: 0.0, y: 0.0 }, Player));
    ecs.insert_resource(Score::default());
    all_update_systems.run_with(&mut ecs, false, &mut save_data);

    let mut update = Schedule::default();
    if ecs.get_resource::<Score>().is_some() {
        update.add_systems(all_update_systems);
    }

    for _ in 0..10 {
        update.run_with(&mut ecs, true, (&mut save_data, more_params()));
    }
}

#[derive(Default, Component)]
struct Position {
    x: f32,
    y: f32,
}

#[derive(Debug, Component)]
struct Player;

#[derive(Debug, Default, Resource)]
struct Score {
    highest_player: Option<Entity>,
    highest_score: f32,
}

#[derive(Debug, Default, Parameter)]
struct SaveData {
    highest_score: f32,
}

fn more_params() -> impl Params {}

fn all_update_systems() -> impl Systems {
    (update_players, weird.after(update_players))
}

#[system]
fn update_players(
    mut players: Query<(Entity, &mut Position), With<Player>>,
    mut score: Res<&mut Score>,
    mut save_data: Param<&mut SaveData>,
    removed_players: Removed<Player>,
) {
    for removed_player in removed_players {
        if score.highest_player == Some(removed_player) {
            score.highest_player = None;
        }
    }

    for (player_entity, player_position) in &mut players {
        player_position.x += 1.0;
        player_position.y += 1.0;

        if player_position.y > score.highest_score {
            score.highest_score = player_position.y;
            score.highest_player = Some(player_entity);
        }
    }

    save_data.highest_score = score.highest_score.max(save_data.highest_score);
}

#[system]
fn weird(
    mut added: Query<EntityMut, (Added<Entity>, Without<Player>)>,
    _: Query<EntityRef, With<Player>>,
    removed: Removed<Entity>,
    mut commands: Commands,
) {
    for mut entity in &mut added {
        println!("{:?}", entity.id());
        println!("{:?}", entity.get_mut::<Player>());
    }

    for removed_entity in removed {
        println!("{removed_entity:?}");
    }

    commands.spawn(Position::default());
}
