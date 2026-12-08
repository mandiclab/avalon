//! Prints the installed Steam games found on this machine:
//! `cargo run -p avalon-steam --example list`

use avalon_core::GameSource;
use avalon_steam::SteamSource;

fn main() {
    let Some(steam) = SteamSource::discover() else {
        eprintln!("Steam installation not found");
        std::process::exit(1);
    };
    println!("Steam: {}", steam.root().display());
    for game in steam
        .installed_games()
        .expect("failed to read the Steam library")
    {
        let cover = match game.artwork.cover.first() {
            Some(avalon_core::Image::File(_)) => "local",
            Some(avalon_core::Image::Url(_)) => "cdn",
            None => "none",
        };
        println!("{:<12} {:<6} {}", game.id, cover, game.title);
    }
}
