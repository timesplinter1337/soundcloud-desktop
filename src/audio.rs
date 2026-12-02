use std::fs::File;
use std::io::{Cursor, Write};
use std::path::Path;
use std::time::Duration;

use anyhow::{anyhow, bail, Context, Result};
use symphonia::core::audio::GenericAudioBufferRef;
use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::errors::Error;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;

#[derive(Debug, Clone)]
pub struct DecodedAudio {
    pub samples: Vec<f32>,
    pub sample_rate: u32,
    pub channels: u16,
    pub duration: Duration,
}

/// Decode a self-contained audio stream (fMP4/AAC from HLS, or progressive MP3).
pub fn decode(data: Vec<u8>) -> Result<DecodedAudio> {
    if data.is_empty() {
        bail!("пустой аудиобуфер");
    }

    let source = Cursor::new(data);
    let stream = MediaSourceStream::new(Box::new(source), Default::default());
    let hint = Hint::new();
    let format_options = FormatOptions::default();
    let metadata_options = MetadataOptions::default();

    let mut format = symphonia::default::get_probe()
        .probe(&hint, stream, format_options, metadata_options)
        .context("Symphonia не распознала контейнер")?;

    let (track_id, mut decoder) = {
        let track = format
            .default_track(TrackType::Audio)
            .ok_or_else(|| anyhow!("в потоке нет аудиодорожки"))?;

        let codec_params = track
            .codec_params
            .as_ref()
            .ok_or_else(|| anyhow!("нет параметров аудиокодека"))?;
        let audio_params = codec_params
            .audio()
            .ok_or_else(|| anyhow!("дорожка не является аудио"))?;

        let decoder_options = AudioDecoderOptions::default();
        let decoder = symphonia::default::get_codecs()
            .make_audio_decoder(audio_params, &decoder_options)
            .context("не удалось создать AAC/MP3-декодер")?;

        (track.id, decoder)
    };

    let mut samples: Vec<f32> = Vec::new();
    let mut sample_rate = 0u32;
    let mut channels = 0usize;
    let mut decoded_buffers = 0usize;

    loop {
        let packet = match format.next_packet() {
            Ok(Some(packet)) => packet,
            Ok(None) => break,
            Err(Error::ResetRequired) => bail!("поток неожиданно сменил формат"),
            Err(error) => return Err(error).context("чтение аудиопакета"),
        };

        if packet.track_id != track_id {
            continue;
        }

        match decoder.decode(&packet) {
            Ok(buffer) => {
                if !append_buffer(&buffer, &mut samples, &mut sample_rate, &mut channels)? {
                    continue;
                }
                decoded_buffers += 1;
            }
            Err(Error::DecodeError(_)) | Err(Error::IoError(_)) => continue,
            Err(error) => return Err(error).context("декодирование аудиопакета"),
        }
    }

    if decoded_buffers == 0 || samples.is_empty() {
        bail!("не удалось декодировать ни одного аудиосэмпла");
    }

    if sample_rate == 0 || channels == 0 {
        bail!("декодер вернул некорректный формат аудио");
    }

    let frames = samples.len() as f64 / channels as f64;
    let duration = Duration::from_secs_f64(frames / sample_rate as f64);

    Ok(DecodedAudio {
        samples,
        sample_rate,
        channels: channels as u16,
        duration,
    })
}

fn append_buffer(
    buffer: &GenericAudioBufferRef<'_>,
    samples: &mut Vec<f32>,
    sample_rate: &mut u32,
    channels: &mut usize,
) -> Result<bool> {
    let spec = buffer.spec();
    let buffer_rate = spec.rate();
    let buffer_channels = spec.channels().count();

    if buffer_channels == 0 {
        return Ok(false);
    }

    if *sample_rate == 0 {
        *sample_rate = buffer_rate;
        *channels = buffer_channels;
    } else if *sample_rate != buffer_rate || *channels != buffer_channels {
        bail!(
            "формат аудио изменился по ходу трека ({} Hz / {} каналов -> {} Hz / {} каналов)",
            *sample_rate,
            *channels,
            buffer_rate,
            buffer_channels
        );
    }

    let count = buffer.samples_interleaved();
    if count == 0 {
        return Ok(false);
    }

    let mut packet_samples = vec![0.0f32; count];
    buffer.copy_to_slice_interleaved(&mut packet_samples);
    samples.extend_from_slice(&packet_samples);

    Ok(true)
}

/// Small helper for manual verification: write decoded audio as 16-bit PCM WAV.
pub fn write_wav(path: &Path, audio: &DecodedAudio) -> Result<()> {
    let channels = audio.channels.max(1);
    let sample_rate = audio.sample_rate.max(1);
    let bits_per_sample = 16u16;
    let block_align = channels * bits_per_sample / 8;
    let byte_rate = sample_rate * block_align as u32;
    let data_len = audio.samples.len() as u32 * 2;
    let riff_len = 36u32.saturating_add(data_len);

    let mut file = File::create(path).context("создание WAV-файла")?;
    file.write_all(b"RIFF")?;
    file.write_all(&riff_len.to_le_bytes())?;
    file.write_all(b"WAVE")?;
    file.write_all(b"fmt ")?;
    file.write_all(&16u32.to_le_bytes())?;
    file.write_all(&1u16.to_le_bytes())?;
    file.write_all(&channels.to_le_bytes())?;
    file.write_all(&sample_rate.to_le_bytes())?;
    file.write_all(&byte_rate.to_le_bytes())?;
    file.write_all(&block_align.to_le_bytes())?;
    file.write_all(&bits_per_sample.to_le_bytes())?;
    file.write_all(b"data")?;
    file.write_all(&data_len.to_le_bytes())?;

    for sample in &audio.samples {
        let value = (sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
        file.write_all(&value.to_le_bytes())?;
    }

    file.flush()?;
    Ok(())
}
