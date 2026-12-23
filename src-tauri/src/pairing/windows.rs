//! Windows' own way of pairing, the one behind its Settings.

use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use windows::{
    Devices::{
        Enumeration::{
            DeviceInformation, DeviceInformationCustomPairing, DeviceInformationKind,
            DeviceInformationUpdate, DevicePairingKinds, DevicePairingRequestedEventArgs,
            DevicePairingResultStatus, DeviceUnpairingResultStatus, DeviceWatcher,
        },
        Radios::{Radio, RadioAccessStatus, RadioKind, RadioState},
    },
    Foundation::{IPropertyValue, TypedEventHandler},
    core::{HSTRING, Interface, Result},
};
use windows_collections::{IIterable, IMapView};

use super::{Bluetooth, Look, named_as_one};

/// Everything Bluetooth reaches, of its old kind (PlayStation) and its new one (Xbox, Steam).
const NEARBY: &str = r#"System.Devices.Aep.ProtocolId:="{e0cbf06c-cd8b-4647-bb8a-263b43f0f974}" OR System.Devices.Aep.ProtocolId:="{bb7bb05e-5972-42b5-94fc-76eaa7084d49}""#;

/// How well it is heard. Once at the start Windows also says how well a paired one was last time.
const STRENGTH: &str = "System.Devices.Aep.SignalStrength";
const CONNECTED: &str = "System.Devices.Aep.IsConnected";
/// What a device of the old kind says it is...
const MAJOR: &str = "System.Devices.Aep.Bluetooth.Cod.Major";
const MINOR: &str = "System.Devices.Aep.Bluetooth.Cod.Minor";
/// ...and one of the new.
const APPEARANCE: &str = "System.Devices.Aep.Bluetooth.Le.Appearance";
const ASKED: [&str; 5] = [STRENGTH, CONNECTED, MAJOR, MINOR, APPEARANCE];

const LOOK_AT: Duration = Duration::from_millis(300);
/// One known from earlier may be paired anew when it does not connect for so
/// long. Of the new kind only one heard this many times, which one that is
/// turned off is not; of the old kind there is no telling.
const STRANGER: Duration = Duration::from_secs(5);
const HEARD: u32 = 3;

pub fn look(look: &Arc<Look>) -> std::result::Result<(), String> {
    watch(look).map_err(|error| error.message())
}

fn watch(look: &Arc<Look>) -> Result<()> {
    let mut nearby: Vec<Nearby> = Vec::new();
    let mut watching: Option<Watching> = None;
    while look.going() {
        let bluetooth = match radio()? {
            None => Bluetooth::Missing,
            Some(radio) if radio.State()? == RadioState::On => Bluetooth::On,
            Some(_) => Bluetooth::Off,
        };
        if super::locked(&look.told).bluetooth != bluetooth {
            look.bluetooth(bluetooth);
        }
        if bluetooth != Bluetooth::On {
            watching = None;
            nearby.clear();
        } else if watching
            .as_ref()
            .is_none_or(|watching| watching.done.load(Ordering::Relaxed))
        {
            // It has looked all round once: it looks again.
            watching = Some(Watching::begin()?);
            nearby.clear();
        }
        if let Some(watching) = &watching {
            for change in watching.changes.try_iter() {
                match change {
                    Change::Came(device) => nearby.push(Nearby {
                        device,
                        heard: 0,
                        waiting: None,
                    }),
                    Change::Changed(update) => {
                        let id = update.Id()?;
                        let heard = value(&update.Properties()?, STRENGTH).is_some();
                        for near in &mut nearby {
                            if near.device.Id()? == id {
                                near.device.Update(&update)?;
                                near.heard += u32::from(heard);
                            }
                        }
                    }
                }
            }
        }
        for Nearby {
            device,
            heard,
            waiting,
        } in &mut nearby
        {
            let known = device.Pairing()?.IsPaired()?;
            if !is_controller(device)? || (!known && !device.Pairing()?.CanPair()?) {
                continue;
            }
            let about = device.Properties()?;
            let alone = known
                && (number(&about, MAJOR).is_some() || *heard >= HEARD)
                && flag(&about, CONNECTED) == Some(false);
            if !alone {
                *waiting = None;
            }
            if !known || (alone && waiting.get_or_insert_with(Instant::now).elapsed() > STRANGER) {
                let name = device.Name()?.to_string();
                let name = if name.is_empty() { "Controller" } else { &name };
                look.found(&device.Id()?.to_string(), name, known);
            }
        }
        thread::sleep(LOOK_AT);
    }
    Ok(())
}

struct Nearby {
    device: DeviceInformation,
    /// How many times since it is looked for.
    heard: u32,
    /// Since when it asks without connecting.
    waiting: Option<Instant>,
}

enum Change {
    Came(DeviceInformation),
    Changed(DeviceInformationUpdate),
}

/// Windows looks around for as long as this is kept.
struct Watching {
    watcher: DeviceWatcher,
    changes: std::sync::mpsc::Receiver<Change>,
    done: Arc<AtomicBool>,
}

impl Watching {
    fn begin() -> Result<Self> {
        let asked: IIterable<HSTRING> = ASKED.map(HSTRING::from).to_vec().into();
        let watcher = DeviceInformation::CreateWatcherWithKindAqsFilterAndAdditionalProperties(
            &HSTRING::from(NEARBY),
            &asked,
            DeviceInformationKind::AssociationEndpoint,
        )?;
        let (tell, changes) = std::sync::mpsc::channel();
        let told = tell.clone();
        watcher.Added(&TypedEventHandler::new(
            move |_, device: windows::core::Ref<DeviceInformation>| {
                if let Some(device) = device.as_ref() {
                    let _ = told.send(Change::Came(device.clone()));
                }
                Ok(())
            },
        ))?;
        watcher.Updated(&TypedEventHandler::new(
            move |_, update: windows::core::Ref<DeviceInformationUpdate>| {
                if let Some(update) = update.as_ref() {
                    let _ = tell.send(Change::Changed(update.clone()));
                }
                Ok(())
            },
        ))?;
        let done = Arc::new(AtomicBool::new(false));
        let ended = Arc::clone(&done);
        watcher.EnumerationCompleted(&TypedEventHandler::new(move |_, _| {
            ended.store(true, Ordering::Relaxed);
            Ok(())
        }))?;
        watcher.Start()?;
        Ok(Self {
            watcher,
            changes,
            done,
        })
    }
}

impl Drop for Watching {
    fn drop(&mut self) {
        let _ = self.watcher.Stop();
    }
}

pub fn pair(id: &str, again: bool) -> std::result::Result<(), String> {
    let said = |error: windows::core::Error| error.message();
    let device = DeviceInformation::CreateFromIdAsync(&HSTRING::from(id))
        .and_then(|device| device.join())
        .map_err(said)?;
    let pairing = device.Pairing().map_err(said)?;
    if again {
        let status = pairing
            .UnpairAsync()
            .and_then(|done| done.join()?.Status())
            .map_err(said)?;
        if status != DeviceUnpairingResultStatus::Unpaired
            && status != DeviceUnpairingResultStatus::AlreadyUnpaired
        {
            return Err(format!("it was not let go of ({})", status.0));
        }
    }
    let custom = pairing.Custom().map_err(said)?;
    // A controller has no number to show or to be typed: that it is wanted is all there is to say.
    custom
        .PairingRequested(&TypedEventHandler::new(
            |_: windows::core::Ref<DeviceInformationCustomPairing>,
             request: windows::core::Ref<DevicePairingRequestedEventArgs>| {
                request.ok()?.Accept()
            },
        ))
        .map_err(said)?;
    let status = custom
        .PairAsync(DevicePairingKinds::ConfirmOnly)
        .and_then(|done| done.join()?.Status())
        .map_err(said)?;
    match status {
        DevicePairingResultStatus::Paired | DevicePairingResultStatus::AlreadyPaired => Ok(()),
        status => Err(format!("Windows answered {}", status.0)),
    }
}

pub fn turn_on() -> std::result::Result<(), String> {
    let on = || -> Result<bool> {
        let Some(radio) = radio()? else {
            return Ok(false);
        };
        Ok(
            Radio::RequestAccessAsync()?.join()? == RadioAccessStatus::Allowed
                && radio.SetStateAsync(RadioState::On)?.join()? == RadioAccessStatus::Allowed,
        )
    };
    match on() {
        Ok(true) => Ok(()),
        Ok(false) => Err("Windows does not allow it".to_owned()),
        Err(error) => Err(error.message()),
    }
}

fn radio() -> Result<Option<Radio>> {
    for radio in Radio::GetRadiosAsync()?.join()? {
        if radio.Kind()? == RadioKind::Bluetooth {
            return Ok(Some(radio));
        }
    }
    Ok(None)
}

fn is_controller(device: &DeviceInformation) -> Result<bool> {
    let about = device.Properties()?;
    let says = says_controller(
        number(&about, MAJOR),
        number(&about, MINOR),
        number(&about, APPEARANCE),
    );
    Ok(says || named_as_one(&device.Name()?.to_string()))
}

/// By Bluetooth's own numbers for what a device is: a joystick or a gamepad.
fn says_controller(major: Option<u32>, minor: Option<u32>, appearance: Option<u32>) -> bool {
    const PERIPHERAL: u32 = 5;
    const JOYSTICK_OR_GAMEPAD: [u32; 2] = [1, 2];
    const APPEARANCES: [u32; 2] = [0x03c3, 0x03c4];
    // Of the minor number, the two upper bits say whether it has keys or a mouse too.
    let old = major == Some(PERIPHERAL)
        && minor.is_some_and(|minor| JOYSTICK_OR_GAMEPAD.contains(&(minor & 0x0f)));
    old || appearance.is_some_and(|appearance| APPEARANCES.contains(&appearance))
}

type About = IMapView<HSTRING, windows::core::IInspectable>;

fn value(about: &About, name: &str) -> Option<IPropertyValue> {
    about.Lookup(&HSTRING::from(name)).ok()?.cast().ok()
}

fn flag(about: &About, name: &str) -> Option<bool> {
    value(about, name)?.GetBoolean().ok()
}

/// Whichever kind of number it is kept as.
fn number(about: &About, name: &str) -> Option<u32> {
    let value = value(about, name)?;
    value
        .GetUInt32()
        .or_else(|_| value.GetUInt16().map(u32::from))
        .or_else(|_| value.GetUInt8().map(u32::from))
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_controller_says_what_it_is() {
        // A DualSense: 0x002508.
        assert!(says_controller(Some(5), Some(2), None));
        // An Xbox one.
        assert!(says_controller(None, None, Some(0x03c4)));
        // A keyboard, a mouse, a headset.
        assert!(!says_controller(Some(5), Some(0x10), None));
        assert!(!says_controller(None, None, Some(0x03c2)));
        assert!(!says_controller(Some(4), Some(1), None));
        assert!(!says_controller(None, None, None));
    }

    /// What is around is this computer's own matter: only that Windows answers is tried.
    #[test]
    #[ignore = "asks the computer's own Bluetooth"]
    fn windows_looks_around() {
        println!(
            "bluetooth: {:?}",
            radio().unwrap().map(|radio| radio.State())
        );
        let watching = Watching::begin().unwrap();
        thread::sleep(Duration::from_secs(4));
        for change in watching.changes.try_iter() {
            if let Change::Came(device) = change {
                let about = device.Properties().unwrap();
                println!(
                    "controller {} paired {} strength {:?} connected {:?} class {:?}/{:?} appearance {:?}",
                    is_controller(&device).unwrap(),
                    device.Pairing().unwrap().IsPaired().unwrap(),
                    value(&about, STRENGTH).map(|strength| strength.GetInt32()),
                    flag(&about, CONNECTED),
                    number(&about, MAJOR),
                    number(&about, MINOR),
                    number(&about, APPEARANCE),
                );
            }
        }
    }
}
