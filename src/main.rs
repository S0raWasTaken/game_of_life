// 1. Any live cell with fewer than two live neighbours dies.
// 2. Any live cell with two or three lives to the next generation.
// 3. Any live cell with more than three live neighbours dies.
// 4. Any dead cell with exactly three live neighbours lives.

use raylib::prelude::KeyboardKey::*;
use raylib::prelude::*;
use crate::cell::Cell;
use crate::ui::{Mode, draw_menu};
use crate::level_maker::level_maker;

const WIDTH: usize = 700;
const HEIGHT: usize = 700;

const GRID_SIZE: usize = 50; // Square
const CELL_SIZE: usize = HEIGHT/GRID_SIZE;

type Draw<'any> = RaylibDrawHandle<'any>;
type GameGrid = [[Cell; GRID_SIZE]; GRID_SIZE];

mod cell;
mod patterns;
mod ui;
mod level_maker;

enum State {
    Menu,
    Pause,
    LevelMaker,
    Run,
}

struct Game {
    pub grid: GameGrid,
    pub state: State,
    pub sub_title: String,
    pub run_fps: u32, 
}

impl Game {
    pub fn default() -> Self {
        Self {
            grid: blank_game(),
            state: State::Menu,
            sub_title: String::from("Menu"),
            run_fps: 6,
        }
    }

    pub fn init(&mut self, mode: Mode) {
        let once = std::sync::Once::new();
        let grid = &mut self.grid;
        let mut sub_title = "";
        for (y, row) in grid.iter_mut().enumerate() {
            for (x, cell) in row.iter_mut().enumerate() {
                match mode {
                    Mode::Random => {
                        let is_alive = rand::random();
                        cell.set_state(is_alive);
                        once.call_once(|| sub_title = "random");
                    },
                    Mode::Example(example) => {
                        cell.set_state(example.get().contains(&(x, y)));
                        once.call_once(|| sub_title = example.display_simple());
                    }
                }   
            }
        }
        self.sub_title(sub_title);
    }

    fn draw_only(&self, d: &mut Draw) {
        for row in self.grid {
            for cell in row {
                cell.draw(d);
            }
        }
    }
    
    fn tick(&mut self, d: &mut Draw) {
        key_down! {
            d,
            KEY_ESCAPE => {
                self.menu();
                d.set_target_fps(60);  
                return;
            }
            KEY_SPACE => {
                self.pause();
                d.set_target_fps(60);
                return;
            }
        }
        
        d.clear_background(Color::BLACK);
        
        let grid_copy = self.grid;
        let grid = &mut self.grid;
        for row in grid {
            for cell in row {
                cell.tick(grid_copy, d);
            }
        }
        gen_grid(d);

    }

    pub fn clear(&mut self) {
        self.grid = blank_game();
    }

    pub fn sub_title(&mut self, new: impl Into<String>) {
        self.sub_title = new.into();
    }

    pub fn menu(&mut self) {
        self.state = State::Menu;
    }

    pub fn pause(&mut self) {
        self.state = State::Pause;
    }
    pub fn level_maker(&mut self) {
        self.state = State::LevelMaker;
    }

    pub fn run(&mut self) {
        self.state = State::Run;
    }

    pub fn increase_fps(&mut self) {
        self.run_fps = self.run_fps.saturating_add(1);
    }

    pub fn decrease_fps(&mut self) {
        self.run_fps = 1.max(self.run_fps - 1);
    }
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
        .build();

    rl.set_target_fps(60);
    rl.set_exit_key(Some(KEY_Q));

    let mut game = Game::default();

    while !rl.window_should_close() {
        rl.set_window_title(&thread, &format!("Game of Life - {}", game.sub_title));
        let mut draw = rl.begin_drawing(&thread);

        match game.state {
            State::Menu => draw_menu(&mut draw, &mut game),
            State::Pause => handle_pause(&mut draw, &mut game),
            State::LevelMaker => level_maker(&mut draw, &mut game),
            State::Run => game.tick(&mut draw),
        }
    }
}

fn handle_pause(d: &mut Draw, game: &mut Game) {
    d.clear_background(Color::BLACK);
    game.draw_only(d);
    gen_grid(d);
    
    key_down! {
        d,
        KEY_SPACE => {
            game.run();
            d.set_target_fps(game.run_fps);
        }
    }
}

fn blank_game() -> GameGrid {
    let mut grid = [[Cell::default(); GRID_SIZE]; GRID_SIZE];
    for (y, row) in grid.iter_mut().enumerate() {
        for (x, cell) in row.iter_mut().enumerate() {
            cell.set_pos(x, y);
        }
    }
    grid
}

