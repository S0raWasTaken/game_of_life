// 1. Any live cell with fewer than two live neighbours dies.
// 2. Any live cell with two or three lives to the next generation.
// 3. Any live cell with more than three live neighbours dies.
// 4. Any dead cell with exactly three live neighbours lives.

// use raylib::prelude::KeyboardKey::*;
use raylib::prelude::*;
use crate::basics::Cell;
use crate::patterns::*;

const WIDTH: usize = 600;
const HEIGHT: usize = 600;

const GRID_SIZE: usize = 50; // Square
const CELL_SIZE: usize = WIDTH/GRID_SIZE;

type Draw<'any> = RaylibDrawHandle<'any>;
type Game = [[Cell; GRID_SIZE]; GRID_SIZE];

mod basics;
mod patterns;

fn init() -> Game {
    let mut game = [[Cell::default(); GRID_SIZE]; GRID_SIZE];
    
    for (y, row) in game.iter_mut().enumerate() {
        for (x, cell) in row.iter_mut().enumerate() {
            let is_alive = rand::random();
            *cell = Cell::new(is_alive, (x, y));
            // *cell = Cell::new(SMALL_SHIP.contains(&(x, y)), (x, y));
        }
    }
    game
}

fn gen_grid(d: &mut Draw) {
    for i in 0..GRID_SIZE {
        let x = (i * CELL_SIZE) as i32;
        let y = (i * CELL_SIZE) as i32;
        
        d.draw_line(x, 0, x, HEIGHT as i32, Color::new(25, 25, 25, 255));
        d.draw_line(0, y, WIDTH as i32, y, Color::new(25, 25, 25, 255));
    }
}

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(WIDTH as i32, HEIGHT as i32)
        .title("Game of Life")
        .build();

    rl.set_target_fps(2);

    let mut game = init();

    while !rl.window_should_close() {
        let mut draw = rl.begin_drawing(&thread);
        draw.clear_background(Color::BLACK);

        let game_copy = game;
        for row in &mut game {
            for cell in row {
                cell.tick(game_copy, &mut draw);
            }
        }
        gen_grid(&mut draw);
        println!("tick");
    }
}


