use rfd::FileDialog;

type AliveCell = (usize, usize);

pub fn save_pattern(grid: Vec<AliveCell>) {
    let Some(path) = FileDialog::new()
        .add_filter("Game of Life pattern", &["gol"])
        .set_file_name("pattern.gol")
        .save_file() else { return; };

    let Ok(encoded) = wincode::serialize(&grid) else {
        return eprintln!("Failed to serialize pattern");
    };

    if let Err(e) = std::fs::write(&path, encoded) {
        eprintln!("{e}");
    }
}

pub fn load_pattern() -> Option<Vec<AliveCell>> {
    let path = FileDialog::new()
        .add_filter("Game of Life pattern", &["gol"])
        .pick_file()?;
    let data = std::fs::read(&path).ok()?;
    wincode::deserialize(&data).ok()
}
