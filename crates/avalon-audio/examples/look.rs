//! What avalon makes of a song: `cargo run --release --example look -- <song> [picture.png] [samples.f32]`

use std::{fs, path::Path, time::Instant};

use avalon_audio::{reader::Reader, spectrum};

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let song = args.next().ok_or("which song?")?;
    let song = Path::new(&song);

    let mut reader = Reader::open(song)?;
    let (rate, channels, bits) = (reader.rate(), reader.channels(), reader.bits());
    println!(
        "{rate} Hz, {channels} channels, bits {bits:?}, frames {:?}",
        reader.frames()
    );
    let start = Instant::now();
    let picture = spectrum::look(song, || false)?.ok_or("stopped")?;
    println!(
        "cliff {:?}, {:?}, looked at in {:?}",
        picture.cliff(),
        picture.loudness,
        start.elapsed()
    );
    if let Some(file) = args.next() {
        picture.save(Path::new(&file)).map_err(|e| e.to_string())?;
    }
    if let Some(file) = args.next() {
        let mut bytes = Vec::new();
        while let Some(samples) = reader.read()? {
            bytes.extend(samples.iter().flat_map(|sample| sample.to_le_bytes()));
        }
        fs::write(file, bytes).map_err(|e| e.to_string())?;
    }
    Ok(())
}
