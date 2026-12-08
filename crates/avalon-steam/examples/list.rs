//! Prints the Steam games found on this machine:
//! `cargo run -p avalon-steam --example list`

use avalon_core::{GameSource, Image};
use avalon_steam::SteamSource;

fn main() {
    let Some(steam) = SteamSource::discover() else {
        eprintln!("Steam installation not found");
        std::process::exit(1);
    };
    println!("Steam: {}", steam.root().display());
    let mut games = steam.games().expect("failed to read the Steam library");
    games.sort_by(|a, b| a.title.cmp(&b.title));
    for game in &games {
        let cover = match game.artwork.cover.first() {
            Some(Image::File(_)) => "local",
            Some(Image::Url(_)) => "cdn",
            None => "none",
        };
        let state = if game.installed { "installed" } else { "owned" };
        println!("{:<14} {:<9} {:<5} {}", game.id, state, cover, game.title);
    }
    let installed = games.iter().filter(|g| g.installed).count();
    println!("{} games, {installed} installed", games.len());
}
