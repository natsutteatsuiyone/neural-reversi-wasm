#![cfg_attr(
    target_env = "msvc",
    allow(
        linker_messages,
        reason = "localized MSVC import-library creation output is informational"
    )
)]

mod benchmark;
mod bitboard;
mod board;
mod config;
mod constants;
mod disc;
mod endgame_solver;
mod eval;
mod flip;
mod game;
mod game_state;
#[cfg(test)]
mod kernel_tests;
mod legal_moves;
mod level;
mod move_list;
mod player_color;
mod probcut;
mod probcut_datagen;
mod score;
mod search;
mod square;
mod stability;
mod transposition_table;
mod types;
mod util;

pub use benchmark::BenchmarkRunner;
pub use endgame_solver::{EndgameSolveResult, EndgameSolver};
pub use game::Game;
pub use probcut_datagen::{ProbCutDatagen, ProbCutDatagenResult};
