//! Windows' Core Audio. It can be asked everything but one thing: to use
//! another output. That is `IPolicyConfig`, which Windows' own sound settings
//! use and Microsoft never wrote down; it has been the same since Windows 7.

use std::ffi::c_void;

use windows::{
    Win32::{
        Devices::FunctionDiscovery::PKEY_Device_FriendlyName,
        Media::Audio::{
            DEVICE_STATE_ACTIVE, ERole, Endpoints::IAudioEndpointVolume, IMMDevice,
            IMMDeviceEnumerator, MMDeviceEnumerator, eConsole, eMultimedia, eRender,
        },
        System::Com::{
            CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
            CoUninitialize, STGM_READ,
        },
    },
    core::{GUID, HRESULT, HSTRING, IUnknown, Interface, PCWSTR, Result},
};

use super::{Output, SPAN_DB, Sound};

pub fn sound() -> Result<Sound> {
    let _com = Com::begin();
    let devices = devices()?;
    // Nothing plugged in is not a failure: there is just nothing to set.
    let Ok(now) = in_use(&devices) else {
        return Ok(Sound::default());
    };
    // SAFETY: plain calls on objects held here.
    unsafe {
        let volume = volume_of(&now)?;
        let level = if volume.GetMute()?.as_bool() || volume.GetMasterVolumeLevelScalar()? == 0.0 {
            0.0
        } else {
            let (top, span) = reach(&volume)?;
            (1.0 + (volume.GetMasterVolumeLevel()? - top) / span).clamp(0.0, 1.0)
        };
        let all = devices.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
        let mut outputs = Vec::new();
        for at in 0..all.GetCount()? {
            let device = all.Item(at)?;
            outputs.push(Output {
                id: id_of(&device)?,
                name: device
                    .OpenPropertyStore(STGM_READ)?
                    .GetValue(&PKEY_Device_FriendlyName)?
                    .to_string(),
            });
        }
        Ok(Sound {
            volume: Some(level),
            outputs,
            chosen: Some(id_of(&now)?),
        })
    }
}

pub fn set_volume(level: f32) -> Result<()> {
    let _com = Com::begin();
    // SAFETY: plain calls on objects held here.
    unsafe {
        let volume = volume_of(&in_use(&devices()?)?)?;
        if level > 0.0 {
            let (top, span) = reach(&volume)?;
            volume.SetMasterVolumeLevel(top - span * (1.0 - level), std::ptr::null())?;
            volume.SetMute(false, std::ptr::null())?;
        } else {
            volume.SetMasterVolumeLevelScalar(0.0, std::ptr::null())?;
        }
    }
    Ok(())
}

pub fn choose(id: &str) -> Result<()> {
    const POLICY_CONFIG: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);
    const I_POLICY_CONFIG: GUID = GUID::from_u128(0xf8679f50_850a_41cf_9c72_430f290290c8);
    /// Where `SetDefaultEndpoint` is in it: after the three of every interface and ten more.
    const SET_DEFAULT_ENDPOINT: usize = 13;
    type SetDefaultEndpoint = unsafe extern "system" fn(*mut c_void, PCWSTR, ERole) -> HRESULT;

    let _com = Com::begin();
    let id = HSTRING::from(id);
    // SAFETY: an object that says it is an `IPolicyConfig` has this function at this place; it is
    // let go of before the end.
    unsafe {
        let object: IUnknown = CoCreateInstance(&POLICY_CONFIG, None, CLSCTX_ALL)?;
        let mut config = std::ptr::null_mut();
        object.query(&I_POLICY_CONFIG, &mut config).ok()?;
        let held = IUnknown::from_raw(config);
        let functions = *held.as_raw().cast::<*const *const c_void>();
        let set: SetDefaultEndpoint = std::mem::transmute(*functions.add(SET_DEFAULT_ENDPOINT));
        // Calls may have an output of their own (a headset): that one stays.
        for role in [eConsole, eMultimedia] {
            set(held.as_raw(), PCWSTR(id.as_ptr()), role).ok()?;
        }
    }
    Ok(())
}

fn devices() -> Result<IMMDeviceEnumerator> {
    // SAFETY: COM is there for as long as `Com` is.
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
}

fn in_use(devices: &IMMDeviceEnumerator) -> Result<IMMDevice> {
    // SAFETY: as above.
    unsafe { devices.GetDefaultAudioEndpoint(eRender, eMultimedia) }
}

fn volume_of(device: &IMMDevice) -> Result<IAudioEndpointVolume> {
    // SAFETY: as above.
    unsafe { device.Activate(CLSCTX_ALL, None) }
}

fn id_of(device: &IMMDevice) -> Result<String> {
    // SAFETY: the text is ours to free, once it has been copied.
    unsafe {
        let id = device.GetId()?;
        let copy = id.to_string();
        CoTaskMemFree(Some(id.as_ptr().cast()));
        Ok(copy?)
    }
}

/// The loudest an output goes, and how far below that a volume begins: some do
/// not go down as far as others. In decibels.
fn reach(volume: &IAudioEndpointVolume) -> Result<(f32, f32)> {
    let (mut least, mut most, mut step) = (0.0, 0.0, 0.0);
    // SAFETY: the three are there to be written to.
    unsafe { volume.GetVolumeRange(&mut least, &mut most, &mut step)? };
    Ok((most, SPAN_DB.min((most - least).max(1.0))))
}

/// COM on this thread, until it is dropped.
struct Com(bool);

impl Com {
    fn begin() -> Self {
        // SAFETY: each success is matched by the call in `drop`.
        Self(unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok())
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        if self.0 {
            // SAFETY: it was begun on this thread.
            unsafe { CoUninitialize() }
        }
    }
}

#[cfg(test)]
mod tests {
    use windows::Win32::Media::Audio::eCommunications;

    use super::*;

    /// Sets this computer to what it is set to already: nothing changes. By hand:
    /// `cargo test -p avalon sets_the_same_again -- --ignored --nocapture`
    #[test]
    #[ignore = "needs a computer with sound"]
    fn sets_the_same_again() {
        let before = sound().unwrap();
        println!("{before:#?}");
        let chosen = before.chosen.unwrap();
        let calls = || {
            let _com = Com::begin();
            let calls = unsafe {
                devices()
                    .unwrap()
                    .GetDefaultAudioEndpoint(eRender, eCommunications)
            };
            id_of(&calls.unwrap()).unwrap()
        };
        let calls_before = calls();
        choose(&chosen).unwrap();
        assert_eq!(calls(), calls_before);
        let after = sound().unwrap();
        assert_eq!(after.chosen.as_ref(), Some(&chosen));
        assert_eq!(after.outputs, before.outputs);
        if let Some(level) = before.volume.filter(|level| *level > 0.0) {
            set_volume(level).unwrap();
            assert!((sound().unwrap().volume.unwrap() - level).abs() < 0.01);
        }
    }
}
