# Game of Life
Just a small little Conway's Game of Life project, made using Raylib.

## Game modes
1. Random
  - Generates a random pattern of alive and dead cells, and runs the game.
2. Examples
  - There are 7 examples you can choose to look at
3. Custom Game
  - The level creator lets you make your own game of life set.

## Keybinds
### Global
- Q: Close the window.

### Menu
- [1-8]: Select between Random or Example game modes.
- 0: Enter the level maker and create your custom game.
- Left/Right Arrow: Set the target number of generations (frames) per second.

### Running Game
- Escape (Hold): Go back to the menu.
- Space (Hold): Pause / Resume. 

### Level Maker
- Enter: Play custom game.
- Mouse click: Toggle targeted cell state.

## Building
For my own convenience, Raylib is using OpenGL 2.1, but it's not a hard requirement, rather it's a limitation of my own current hardware, by the time I was writing this code.
You may remove the `features = ["opengl_21"]` option in `Cargo.toml` if you so desire.

As usual, you will need `rust` and `cargo` installed. Installation methods may vary from OS to OS, but visiting rustup's website is generally the way to go.

In your cloned repository's root folder, simply run:
```sh
cargo build --release
```
Your binary will be found in `target/release/game_of_life`.

You can also just easily compile and run it in sequence without much hassle by running:
```sh
cargo run --release
```
