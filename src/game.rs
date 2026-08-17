use raylib::prelude::{KeyboardKey::*, *};
use crate::{GameGrid, gen_grid, Draw, Mode, blank_game, key_down};
use std::collections::HashSet;

pub enum State {
    Menu,
    Pause,
    LevelMaker,
    Run,
}

pub struct Game {
    pub grid: GameGrid,
    pub state: State,
    pub sub_title: String,
    pub run_fps: u32, 
}

impl Default for Game {
    fn default() -> Self {
        Self {
            grid: blank_game(),
            state: State::Menu,
            sub_title: String::from("Menu"),
            run_fps: 6,
        }
    }
}

impl Game {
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

    pub fn draw_only(&self, d: &mut Draw) {
        for row in self.grid {
            for cell in row {
                cell.draw(d);
            }
        }
    }
    
    pub fn tick(&mut self, d: &mut Draw) {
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

        let mut group = HashSet::new();

        let alive_cells = self.save();
        group.extend(alive_cells.iter().copied());

        let grid_copy = self.grid;
        for (x, y) in alive_cells {
            grid_copy[y][x].add_neighbours_to_group(&mut group);
        }

        for (x, y) in group {
            self.grid[y][x].tick(grid_copy, d);
        }

        // let grid_copy = self.grid;
        // let grid = &mut self.grid;
        // for row in grid {
        //     for cell in row {
        //         cell.tick(grid_copy, d);
        //     }
        // }
        gen_grid(d);
        overlay(d);
    }

    pub fn save(&self) -> Vec<(usize, usize)> {
        self.grid.iter()
            .enumerate()
            .flat_map(|(y, row)| {
                row.iter()
                    .enumerate()
                    .filter(|(_, cell)| cell.alive)
                    .map(move |(x, _)| (x, y))
            }).collect()              
    }

    pub fn load(&mut self, data: &[(usize, usize)]) {
        for row in &mut self.grid {
            for cell in row {
                cell.set_state(data.contains(&cell.position));
            }
        }
    }

    pub fn clear(&mut self) {
        self.grid = blank_game();
    }

    pub fn sub_title(&mut self, new: impl Into<String>) {
        self.sub_title = new.into();
    }

    pub fn menu(&mut self) {
        self.state = State::Menu;
        self.sub_title("Menu");
    }

    pub fn pause(&mut self) {
        self.state = State::Pause;
    }
    
    pub fn level_maker(&mut self) {
        self.state = State::LevelMaker;
        self.sub_title("Level Maker")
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

use crate::ui;

fn overlay(d: &mut Draw) {
    let config = ui::CONFIG;
    d.draw_text("Esc - Menu", config.left_padding, config.top_padding, config.small_font, config.faded_foreground);
    d.draw_text("Space - Pause", config.left_padding, config.top_padding*2 + config.small_font, config.small_font, config.faded_foreground);    
}
