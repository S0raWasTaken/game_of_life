use raylib::prelude::*;
use raylib::prelude::KeyboardKey::*;

use crate::{Draw, Game, HEIGHT};
use crate::patterns::*;

pub const CONFIG: __Config = __Config {
    left_padding: 5,
    top_padding: 5,
    font_size: 30,
    small_font: 15,
    foreground: Color::RAYWHITE,
    faded_foreground: Color::new(222, 222, 222, 100),
    background: Color::BLACK,
};

pub struct __Config {
    pub left_padding: i32,
    pub top_padding: i32,
    pub font_size: i32,
    pub small_font: i32,
    pub foreground: Color,
    pub faded_foreground: Color,
    pub background: Color,
}

pub enum Mode {
    Random,
    Example(Patterns),
}

#[macro_export]
macro_rules! key_down {
    ($rl:expr,
        $($key:expr => {$($expr:tt)*})*) => {
           $(
            if $rl.is_key_pressed($key) {
                $($expr)*
            }
       )*
    };
}

pub fn draw_menu(d: &mut Draw, game: &mut Game) {
    let __Config {
        left_padding,
        top_padding,
        font_size,
        small_font,
        foreground,
        background,
        ..
    } = CONFIG;

    let run = |d: &mut Draw, game: &mut Game| {
        d.set_target_fps(game.run_fps);
        game.run();
    };

    game.clear();

    d.clear_background(background);

    d.draw_text("1. Random", left_padding, top_padding, font_size, foreground);

    let examples = Patterns::get_all();
    for (idx, example) in examples.iter().enumerate() {
        d.draw_text(&example.display(idx), left_padding, top_padding + (2 + idx as i32) * font_size, font_size, foreground);
    }

    d.draw_text("Hold ESC - Menu :: Q - Exit", left_padding, HEIGHT as i32 - top_padding - small_font, small_font, foreground);
    d.draw_text(&format!("< Target FPS: {} >", game.run_fps), left_padding, HEIGHT as i32 - top_padding*2 - small_font*2, small_font, foreground);
    d.draw_text("0. Custom Level", left_padding, HEIGHT as i32 - top_padding*2 - font_size*8, font_size, foreground);

    key_down! {
        d,
        KEY_RIGHT => {
            game.increase_fps();
        }
        KEY_LEFT => {
            game.decrease_fps();
        }
    }
    
    key_down! {
        d,
        KEY_ONE => {
            game.init(Mode::Random);
            game.sub_title("Random");
            run(d, game);
        }
        KEY_TWO => {
            let example = examples[0];
            game.init(Mode::Example(example));
            run(d, game);
        }
        KEY_THREE => {
            let example = examples[1];
            game.init(Mode::Example(example));
            run(d, game);
        }
        KEY_FOUR => {
            let example = examples[2];
            game.init(Mode::Example(example));
            run(d, game);
        }
        KEY_FIVE => {
            let example = examples[3];
            game.init(Mode::Example(example));
            run(d, game);
        }
        KEY_SIX => {
            let example = examples[4];
            game.init(Mode::Example(example));
            run(d, game);
        }
        KEY_SEVEN => {
            let example = examples[5];
            game.init(Mode::Example(example));
            run(d, game);
        }
        KEY_EIGHT => {
            let example = examples[6];
            game.init(Mode::Example(example));
            run(d, game);
        }
        KEY_ZERO => {
            game.level_maker();
        }
    }
}
