use crate::patterns::Patterns::*;

#[derive(Clone, Copy)]
pub enum Patterns {
      Glider,
      Blinker,
      Toad,
      Beacon,
      Lwss,
      Pulsar,
      GosperGlider,
}

impl Patterns {
      pub fn get(&self) -> Example {
            match self {
                  Glider => SMALL_SHIP,
                  Blinker => BLINKER,
                  Toad => TOAD,
                  Beacon => BEACON,
                  Lwss => LWSS,
                  Pulsar => PULSAR,
                  GosperGlider => GOSPER_GLIDER,
            }
      }

      pub fn get_all() -> &'static [Self] {
            &[
                  Glider,
                  Blinker,
                  Toad,
                  Beacon,
                  Lwss,
                  Pulsar,
                  GosperGlider,
            ]
      }

      pub fn display(&self, index: usize) -> String {
            format!("{}. {}", index + 2, self.display_simple())
      }

      pub fn display_simple(&self) -> &'static str {
            match self {
                  Glider =>    "Glider",
                  Blinker =>   "Blinker",
                  Toad =>      "Toad",
                  Beacon =>    "Beacon",
                  Lwss => "Lightweight Spaceship (LWSS)",
                  Pulsar => "Pulsar",
                  GosperGlider => "Gosper's Glider Gun",
            }
      }
}

type Example = &'static [(usize, usize)];

pub const SMALL_SHIP: Example = &[
                 (2,0),
    (0, 1),      (2,1),
          (1, 2),(2,2)
];

pub const BLINKER: Example = &[
      (23,24),(24,24),(25,24)
];

pub const TOAD: Example = &[
              (24,24),(25,24),(26,24),
      (23,25),(24,25),(25,25)
];

pub const BEACON: Example = &[
      (23,23),(24,23),
      (23,24),(24,24),
                      (25,25),(26,25),
                      (25,26),(26,26)    
];

pub const LWSS: Example = &[
              (23,23),              (26,23),
      (22,24),
      (22,25),                      (26,25),
      (22,26),(23,26),(24,26),(25,26)
];

pub const PULSAR: Example = &[
                        (20,18),(21,18),(22,18),          (26,18),(27,18),(28,18),

      (18,20),(23,20),          (25,20),(30,20),
      (18,21),(23,21),          (25,21),(30,21),
      (18,22),(23,22),          (25,22),(30,22),
                        (20,23),(21,23),(22,23),          (26,23),(27,23),(28,23),

                        (20,25),(21,25),(22,25),          (26,25),(27,25),(28,25),
      (18,26),(23,26),          (25,26),(30,26),
      (18,27),(23,27),          (25,27),(30,27),
      (18,28),(23,28),          (25,28),(30,28),
                        (20,30),(21,30),(22,30),          (26,30),(27,30),(28,30),
      
];

pub const GOSPER_GLIDER: Example = &[
      (7,24),(8,24),
      (7,25),(8,25),

      (17,24),(17,25),(17,26),
      (18,23),(18,27),
      (19,22),(19,28),
      (20,22),(20,28),
      (21,25),
      (22,23),(22,27),
      (23,24),(23,25),(23,26),
      (24,25),

      (27,22),(27,23),(27,24),
      (28,22),(28,23),(28,24),
      (29,21),(29,25),
      (31,20),(31,21),(31,25),(31,26),

      (41,22),(41,23),(42,22),(42,23)
];
