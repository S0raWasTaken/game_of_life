use crate::{
    CELL_SIZE,
    GRID_SIZE,
    Draw,
    GameGrid,
};

use raylib::prelude::*;
use std::collections::HashSet;

const COLOUR_MULTIPLIER: u8 = 50;

#[derive(Clone, Copy, Default, Debug, Eq, Hash, PartialEq)]
pub struct Cell {
    pub alive: bool,
    pub position: (usize, usize),
    generations_alive: u8, // Saturating
}

impl Cell {    
    pub fn draw(&self, d: &mut Draw) {
        if !self.alive { return; }
        
        let (a, b) = self.position;
        let (x, y) = (a as i32 * CELL_SIZE as i32, b as i32 * CELL_SIZE as i32);
     
        // The more generations this cell has been alive in a row,
        // the more red it gets.
        let colour_factor = self.generations_alive.saturating_mul(COLOUR_MULTIPLIER);
        
        d.draw_rectangle(x, y, CELL_SIZE as i32, CELL_SIZE as i32, Color::new(255 - colour_factor, 255, 255 - colour_factor, 255));
    }

    pub fn tick(&mut self, game: GameGrid, d: &mut Draw) {
        if self.alive {
            self.generations_alive = self.generations_alive.saturating_add(1);
            self.draw(d);
        } else {
            self.generations_alive = 0;
        }
        
        let alive_neighbours = self.alive_neighbours(game);
        
        match (self.alive, alive_neighbours) {
            (true, ..2) => self.die(),
            (true, 4..) => self.die(),
            (false, 3) => self.revive(),
            _ => () // Keep alive or dead.
        }

    }
    
    pub fn set_pos(&mut self, x: usize, y: usize) {
        self.position = (x, y);
    }

    pub fn set_state(&mut self, is_alive: bool) {
        self.alive = is_alive;
    }

    pub fn flip_state(&mut self) {
        self.alive = !self.alive;
    }

    pub fn revive(&mut self) {
        self.alive = true;
    }

    pub fn die(&mut self) {
        self.alive = false;
    }

    pub fn add_neighbours_to_group(&self, group: &mut HashSet<(usize, usize)>) {
        let (cell_x, cell_y) = self.position;

        let has_left = cell_x > 0;
        let has_right = cell_x < GRID_SIZE-1;
        let has_up = cell_y > 0;
        let has_down = cell_y < GRID_SIZE-1;

        if has_left {
            group.insert((cell_x -1, cell_y));
        }

        if has_right {
            group.insert((cell_x +1, cell_y));
        }

        if has_up {
            group.insert((cell_x, cell_y -1));
        }

        if has_down {
            group.insert((cell_x, cell_y +1));
        }

        if has_left && has_up {
            group.insert((cell_x -1, cell_y -1));
        }
        
        if has_right && has_up {
            group.insert((cell_x +1, cell_y -1));
        }

        if has_left && has_down {
            group.insert((cell_x -1, cell_y +1));
        }

        if has_right && has_down {
            group.insert((cell_x +1, cell_y +1));
        }
    }

    fn alive_neighbours(&self, game: GameGrid) -> usize {
        let mut alive_count = 0;
        let (cell_x, cell_y) = self.position;

        // This is about neighbours
        let has_left = cell_x > 0;
        let has_right = cell_x < GRID_SIZE-1;
        let has_up = cell_y > 0;
        let has_down = cell_y < GRID_SIZE-1;

        // Left
        if has_left &&
            game[cell_y][cell_x - 1].alive {
            alive_count += 1;
        }

        // Right
        if has_right && game[cell_y][cell_x + 1].alive {
            alive_count += 1;
        }

        // Up
        if has_up && game[cell_y - 1][cell_x].alive {
            alive_count += 1;
        }

        // Down
        if has_down && game[cell_y + 1][cell_x].alive {
            alive_count += 1;
        }

        // Diagonal Top Left
        if has_up && has_left && game[cell_y - 1][cell_x - 1].alive {
            alive_count += 1;
        }

        // Diagonal Top Right
        if has_up && has_right && game[cell_y - 1][cell_x + 1].alive {
            alive_count += 1;
        }

        // Diagonal Bottom Left
        if has_down && has_left && game[cell_y + 1][cell_x - 1].alive {
            alive_count += 1;
        }

        // Diagonal Bottom Right
        if has_down && has_right && game[cell_y + 1][cell_x + 1].alive {
            alive_count += 1;
        }

        alive_count
    }
}
