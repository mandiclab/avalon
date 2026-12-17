//! Prints every feed card there could be for the Steam account on this machine
//! (nothing is kept): `cargo run -p avalon-steam --example feed -- <minutes ahead of UTC>`

use std::time::{Instant, SystemTime, UNIX_EPOCH};

use avalon_core::{Catalog, Clock, Feed, Journal};
use avalon_steam::SteamSource;

fn main() {
    let offset: i64 = std::env::args()
        .nth(1)
        .map_or(0, |minutes| minutes.parse().expect("a number of minutes"));
    let dir = std::env::temp_dir().join(format!("avalon-feed-example-{}", std::process::id()));
    let mut catalog = Catalog::new();
    catalog.register(
        SteamSource::discover()
            .expect("Steam installation not found")
            .with_cache(dir.join("steam")),
    );
    let games = catalog.games().expect("failed to read the Steam library");
    let mut journal = Journal::load(dir.join("journal.json")).expect("a new journal");
    let mut feed = Feed::load(dir.join("feed.json"));
    let clock = Clock {
        now: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("a clock past 1970")
            .as_secs(),
        offset: offset * 60,
    };
    for when in ["new", "again"] {
        let since = Instant::now();
        feed.renew(&catalog, &games, &mut journal, &[], clock)
            .expect("failed to make the feed");
        println!("made {when} in {:?}", since.elapsed());
    }
    println!("on the wishlist: {:?}", feed.wishes());
    for card in feed.today(&[], clock) {
        println!("\n{card:#?}");
    }
    let _ = std::fs::remove_dir_all(dir);
}
