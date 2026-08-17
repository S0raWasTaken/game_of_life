use raylib::prelude::*;
use raylib::prelude::KeyboardKey::*;
use raylib::prelude::MouseButton::MOUSE_BUTTON_LEFT;

use crate::{Game, Draw, CELL_SIZE, GRID_SIZE, key_down, gen_grid, WIDTH, HEIGHT};
use crate::save::{save_pattern, load_pattern};
use crate::ui;

pub fn level_maker(d: &mut Draw, game: &mut Game) {
    d.clear_background(ui::CONFIG.background);

    game.draw_only(d);
    click_detection(d, game);
    
    gen_grid(d);
    overlay(d);
    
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
        KEY_ONE => {
            println!("Attempting save");
            save_pattern(game.save());
        }
        KEY_TWO => {
            let Some(pattern) = load_pattern() else { return; };
            game.load(&pattern);
        }
    }
}

fn overlay(d: &mut Draw) {
    let left_padding = ui::CONFIG.left_padding;
    let top_padding = ui::CONFIG.top_padding;
    let font_size = ui::CONFIG.small_font;
    let colour = ui::CONFIG.faded_foreground;

    let width = WIDTH as i32;
    let height = HEIGHT as i32;
    d.draw_line(0, height/2, width, height/2, Color::RED);
    d.draw_line(width/2, 0, width/2, height, Color::RED);

    d.draw_text("1 - Save", left_padding, top_padding, font_size, colour);
    d.draw_text("2 - Load", left_padding, top_padding*2 + font_size, font_size, colour);
    d.draw_text("Enter - Play", left_padding, top_padding*2 + font_size * 3, font_size, colour);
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
