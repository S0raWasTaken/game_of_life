use raylib::prelude::*;
use raylib::prelude::KeyboardKey::*;
use raylib::prelude::MouseButton::MOUSE_BUTTON_LEFT;

use crate::{Game, Draw, CELL_SIZE, GRID_SIZE, key_down, gen_grid};

pub fn level_maker(d: &mut Draw, game: &mut Game) {
    d.clear_background(Color::BLACK);

    game.draw_only(d);
    click_detection(d, game);
    
    gen_grid(d);
    key_down! {
        d,
        KEY_ENTER => {
            game.run();
            d.set_target_fps(game.run_fps);
            game.sub_title("Custom Game");
        }
        KEY_ESCAPE => {
            game.menu();
            game.sub_title("Menu");
        }
    }
}

fn click_detection(d: &mut Draw, game: &mut Game) {
    if d.is_mouse_button_pressed(MOUSE_BUTTON_LEFT) {
        let pos = d.get_mouse_position();
        let Some((cell_y, cell_x)) = find_clicked_cell(pos.x as i32, pos.y as i32) else {
            return;
        };
        game.grid[cell_y][cell_x].flip_state();
    }
}

//                                                            Y       X
fn find_clicked_cell(mouse_x: i32, mouse_y: i32) -> Option<(usize, usize)> {
    let cell_x = dbg!(mouse_x / CELL_SIZE as i32);
    let cell_y = dbg!(mouse_y / CELL_SIZE as i32);

    let grid_bounds = 0..GRID_SIZE as i32;

    if grid_bounds.contains(&cell_x) && grid_bounds.contains(&cell_y) {
        Some((cell_y as usize, cell_x as usize))
    } else {
        None
    }
}
