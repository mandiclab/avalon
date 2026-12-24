//! As every other program: the system mixes them all, at its own rate.

use cpal::{
    FromSample, InterfaceType, OutputCallbackInfo, SampleFormat, SizedSample, Stream, StreamConfig,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};

use super::{About, Feeder, Output, SIDES};

/// The output that all sound comes out of.
pub fn about() -> About {
    let device = cpal::default_host().default_output_device();
    device.as_ref().map(described).unwrap_or_default()
}

fn described(device: &cpal::Device) -> About {
    let Ok(about) = device.description() else {
        return About::default();
    };
    About {
        name: about.name().to_owned(),
        bluetooth: about.interface_type() == InterfaceType::Bluetooth,
        ..About::default()
    }
}

pub fn open(feeder: &mut dyn FnMut(u32) -> Feeder) -> Result<Output, String> {
    let words = |cause: cpal::Error| cause.to_string();
    let device = cpal::default_host()
        .default_output_device()
        .ok_or("there is no output")?;
    let its_own = device.default_output_config().map_err(words)?;
    let config = its_own.config();
    let feeder = feeder(config.sample_rate);
    let stream = match its_own.sample_format() {
        SampleFormat::I16 => begin::<i16>(&device, config, feeder),
        SampleFormat::I32 => begin::<i32>(&device, config, feeder),
        SampleFormat::U8 => begin::<u8>(&device, config, feeder),
        // The system's own, which it takes everywhere.
        _ => begin::<f32>(&device, config, feeder),
    }
    .map_err(words)?;
    let about = About {
        rate: config.sample_rate,
        ..described(&device)
    };
    Ok(Output::new(about, stream))
}

fn begin<T: SizedSample + FromSample<f32>>(
    device: &cpal::Device,
    config: StreamConfig,
    mut feeder: Feeder,
) -> Result<Stream, cpal::Error> {
    let channels = usize::from(config.channels);
    let lost = feeder.loss();
    let mut two = Vec::new();
    let fill = move |out: &mut [T], info: &OutputCallbackInfo| {
        let when = info.timestamp();
        if let Some(delay) = when.playback.checked_duration_since(when.callback) {
            feeder.set_delay(delay);
        }
        two.resize(out.len() / channels * SIDES, 0.0);
        feeder.fill(&mut two);
        for (frame, sides) in out
            .chunks_exact_mut(channels)
            .zip(two.as_chunks::<SIDES>().0)
        {
            match frame {
                [one] => *one = T::from_sample((sides[0] + sides[1]) / 2.0),
                [left, right, rest @ ..] => {
                    *left = T::from_sample(sides[0]);
                    *right = T::from_sample(sides[1]);
                    rest.fill(T::EQUILIBRIUM);
                }
                [] => {}
            }
        }
    };
    let failed = move |cause: cpal::Error| {
        // It plays on after these.
        use cpal::ErrorKind::{DeviceChanged, RealtimeDenied, Xrun};
        if !matches!(cause.kind(), DeviceChanged | RealtimeDenied | Xrun) {
            lost();
        }
    };
    let stream = device.build_output_stream(config, fill, failed, None)?;
    stream.play()?;
    Ok(stream)
}
