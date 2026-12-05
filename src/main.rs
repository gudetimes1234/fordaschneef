mod character;
mod combat;
mod creation;
mod creatures;
mod draw;
mod game;
mod items;
mod meshgen;
mod player;
mod quests;
mod render;
mod skilltree;
mod spells;
mod stats;
mod ui;
mod util;
mod world;

use creation::Creation;
use game::Game;
use macroquad::prelude::*;

fn conf() -> macroquad::conf::Conf {
    macroquad::conf::Conf {
        miniquad_conf: Conf { window_title: "Sporefen".into(), window_width: 1600, window_height: 900, sample_count: 4, ..Default::default() },
        draw_call_vertex_capacity: 16_000,
        draw_call_index_capacity: 90_000,
        ..Default::default()
    }
}

enum Screen {
    Create(Creation, Option<(world::World, render::Gfx)>, meshgen::DynBatch),
    Play(Box<Game>),
}

mod shots;

#[macroquad::main(conf)]
async fn main() {
    clear_background(Color::new(0.03, 0.07, 0.10, 1.0));
    ui::text_c("Growing mushrooms...", screen_width() * 0.5, screen_height() * 0.5, 32.0, ui::GOLD);
    next_frame().await;
    let gfx = render::Gfx::new();
    let w = world::World::generate();
    let mut screen = Screen::Create(Creation::new(), Some((w, gfx)), meshgen::DynBatch::new());
    let mut script = std::env::var("SPOREFEN_SHOTS").ok().map(shots::Script::new);
    loop {
        let dt = if script.is_some() { 1.0 / 30.0 } else { get_frame_time().min(0.05) };
        let mut start = false;
        if let Some(s) = &mut script {
            start = s.before(&mut screen);
        }
        match &mut screen {
            Screen::Create(c, wg, batch) => {
                let (w, g) = wg.as_ref().unwrap();
                if c.frame(w, g, batch, dt) || start {
                    let (w, g) = wg.take().unwrap();
                    let game = Game::new(w, g, c.name.trim().to_string(), c.app.clone(), c.school, c.cut, c.dye);
                    screen = Screen::Play(Box::new(game));
                }
            }
            Screen::Play(g) => {
                g.t += dt;
                g.handle_keys();
                let free = !g.mouse_over_ui();
                g.update_player(dt, free);
                g.update_enemies(dt);
                g.update_effects(dt);
                g.update_npcs(dt);
                g.update_camera(dt);
                g.draw_world();
                let over = g.draw_ui();
                g.set_mouse_over_ui(over);
            }
        }
        if let Some(s) = &mut script {
            if s.after() {
                break;
            }
        }
        next_frame().await;
    }
}
