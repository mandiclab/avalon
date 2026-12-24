//! Straight to the output, past Windows' mixer (WASAPI's exclusive mode), at the
//! song's own rate. Nothing else is heard until it is let go of.

use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Sender},
    },
    thread::{self, JoinHandle},
    time::Duration,
};

use wasapi::{
    AudioClient, AudioRenderClient, DeviceEnumerator, DeviceEventCallbacks, Direction, Handle,
    Role, SampleType, StreamMode, WasapiError, WaveFormat,
};
use windows::{
    Win32::System::Threading::{AvRevertMmThreadCharacteristics, AvSetMmThreadCharacteristicsW},
    core::w,
};

use super::{
    Feeder, Kind, Refused, SIDES,
    whole::{ALL, Whole, Writer},
};

/// The output asks for more this often, in Windows' tenths of a microsecond: long enough for a busy computer.
const PERIOD: i64 = 200_000;
/// It asks for nothing any more: it is gone.
const PATIENCE_MS: u32 = 2000;

const AUDCLNT_E_DEVICE_IN_USE: i32 = 0x8889_000A_u32 as i32;
const AUDCLNT_E_BUFFER_SIZE_NOT_ALIGNED: i32 = 0x8889_0019_u32 as i32;

/// Its thread, which lets go of the output before this is gone.
pub struct Held {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Drop for Held {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// How many bits it is given, and what holds it.
pub fn open(kind: Kind, feeder: impl FnOnce() -> Feeder) -> Result<(u32, Held), Refused> {
    let feeder = feeder();
    let stop = Arc::new(AtomicBool::new(false));
    let (stopped, (to, opened)) = (stop.clone(), mpsc::channel());
    let thread = thread::Builder::new()
        .name("direct".to_owned())
        .spawn(move || play(kind, feeder, &stopped, &to))
        .map_err(|_| Refused::Not)?;
    let held = Held {
        stop,
        thread: Some(thread),
    };
    let bits = opened.recv().unwrap_or(Err(Refused::Not))?;
    Ok((bits, held))
}

struct Opened {
    client: AudioClient,
    render: AudioRenderClient,
    asks: Handle,
    kind: Whole,
    /// It takes so many at a time.
    frames: usize,
}

fn play(kind: Kind, mut feeder: Feeder, stop: &AtomicBool, told: &Sender<Result<u32, Refused>>) {
    // Undone when the thread ends.
    let _ = wasapi::initialize_mta();
    let lost = feeder.loss();
    let opened = DeviceEnumerator::new()
        .map_err(refused)
        .and_then(|devices| Ok((begin(&devices, kind.rate)?, devices)));
    let (opened, devices) = match opened {
        Ok(opened) => opened,
        Err(cause) => {
            let _ = told.send(Err(cause));
            return;
        }
    };
    // Another one was chosen for all sound: the songs go there too.
    let mut changes = DeviceEventCallbacks::new();
    let elsewhere = feeder.loss();
    changes.set_default_device_callback(move |direction, role, _| {
        if direction == Direction::Render && role == Role::Multimedia {
            elsewhere();
        }
    });
    let _watched = devices.register_notification_callback(changes);
    let _ = told.send(Ok(opened.kind.bits));

    let mut index = 0;
    // SAFETY: undone below, on this same thread.
    let first = unsafe { AvSetMmThreadCharacteristicsW(w!("Pro Audio"), &mut index) };
    if pour(&opened, kind.rate, &mut feeder, stop).is_err() {
        lost();
    }
    let _ = opened.client.stop_stream();
    if let Ok(first) = first {
        // SAFETY: it was given above.
        let _ = unsafe { AvRevertMmThreadCharacteristics(first) };
    }
}

fn pour(
    opened: &Opened,
    rate: u32,
    feeder: &mut Feeder,
    stop: &AtomicBool,
) -> Result<(), WasapiError> {
    let Opened {
        client,
        render,
        asks,
        kind,
        frames,
    } = opened;
    let mut samples = vec![0.0; frames * SIDES];
    let mut bytes = vec![0; samples.len() * kind.bytes];
    let mut writer = Writer::new(*kind);
    // One of these is played while the other is filled.
    feeder.set_delay(Duration::from_secs_f64(
        *frames as f64 * 1.5 / f64::from(rate),
    ));
    render.write_to_device(&bytes, None)?;
    client.start_stream()?;
    while !stop.load(Ordering::Relaxed) {
        asks.wait_for_event(PATIENCE_MS)?;
        feeder.fill(&mut samples);
        writer.write(&samples, &mut bytes);
        render.write_to_device(&bytes, None)?;
    }
    Ok(())
}

fn begin(devices: &DeviceEnumerator, rate: u32) -> Result<Opened, Refused> {
    let device = devices
        .get_default_device_for_role(Direction::Render, Role::Multimedia)
        .map_err(refused)?;
    let client = || device.get_iaudioclient().map_err(refused);
    let first = client()?;
    let (kind, format) = ALL
        .into_iter()
        .find_map(|kind| {
            let format = WaveFormat::new(
                kind.bytes * 8,
                kind.bits as usize,
                SampleType::Int,
                rate as usize,
                SIDES,
                None,
            );
            let format = first.is_supported_exclusive_with_quirks(&format).ok()?;
            Some((kind, format))
        })
        .ok_or(Refused::Rate)?;

    let (usual, least) = first.get_device_period().map_err(refused)?;
    let mut cause = Refused::Not;
    for period in [PERIOD.max(least), usual] {
        let mut tried = started(client()?, &format, period);
        // It takes only so many at a time, and has said how many.
        if let Err((WasapiError::Windows(error), Some(frames))) = &tried
            && error.code().0 == AUDCLNT_E_BUFFER_SIZE_NOT_ALIGNED
        {
            let period = wasapi::calculate_period_100ns((*frames).into(), rate.into());
            tried = started(client()?, &format, period);
        }
        match tried {
            Ok((client, frames)) => {
                let asks = client.set_get_eventhandle().map_err(refused)?;
                let render = client.get_audiorenderclient().map_err(refused)?;
                return Ok(Opened {
                    client,
                    render,
                    asks,
                    kind,
                    frames,
                });
            }
            Err((error, _)) => cause = refused(error),
        }
    }
    Err(cause)
}

/// How many frames it takes at a time; if it would take another number, that one.
fn started(
    mut client: AudioClient,
    format: &WaveFormat,
    period_hns: i64,
) -> Result<(AudioClient, usize), (WasapiError, Option<u32>)> {
    let mode = StreamMode::EventsExclusive { period_hns };
    match client.initialize_client(format, Direction::Render, mode, None) {
        Ok(()) => match client.get_buffer_size() {
            Ok(frames) => Ok((client, frames as usize)),
            Err(cause) => Err((cause, None)),
        },
        Err(cause) => Err((cause, client.get_buffer_size().ok())),
    }
}

fn refused(cause: WasapiError) -> Refused {
    match cause {
        WasapiError::Windows(error) if error.code().0 == AUDCLNT_E_DEVICE_IN_USE => Refused::Busy,
        _ => Refused::Not,
    }
}
