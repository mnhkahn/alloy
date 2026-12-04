//! Original audio blobs for worktree, index and historical previews.
use serde::{Deserialize, Serialize};
use std::io::Cursor;
use symphonia::core::{
    codecs::{CodecParameters, audio::AudioDecoderOptions},
    errors::Error as SymphoniaError,
    formats::{FormatOptions, TrackType, probe::Hint},
    io::MediaSourceStream,
    meta::MetadataOptions,
};

pub const MAX_AUDIO_BYTES: usize = 32 * 1024 * 1024;
const MAX_DECODED_PCM_BYTES: usize = 256 * 1024 * 1024;
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AudioPreview {
    pub asset: String,
    pub bytes: usize,
    pub format: String,
    pub error: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AudioComparison {
    pub left: Option<AudioPreview>,
    pub right: Option<AudioPreview>,
}
pub fn supported_path(path: &str) -> bool {
    std::path::Path::new(path)
        .extension()
        .and_then(|v| v.to_str())
        .is_some_and(|v| {
            matches!(
                v.to_ascii_lowercase().as_str(),
                "mp3"
                    | "wav"
                    | "wave"
                    | "m4a"
                    | "aac"
                    | "aif"
                    | "aiff"
                    | "aifc"
                    | "caf"
                    | "flac"
                    | "mp4"
                    | "ogg"
                    | "oga"
            )
        })
}
pub fn is_ogg(bytes: &[u8]) -> bool {
    bytes.starts_with(b"OggS")
}
/// Decode an Ogg container (Vorbis / FLAC) into 16-bit PCM WAV bytes for AVAudioPlayer.
pub fn decode_ogg_to_wav(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let mss = MediaSourceStream::new(Box::new(Cursor::new(bytes.to_vec())), Default::default());
    let mut hint = Hint::new();
    hint.with_extension("ogg");
    let mut format = symphonia::default::get_probe()
        .probe(
            &hint,
            mss,
            FormatOptions::default(),
            MetadataOptions::default(),
        )
        .map_err(|_| {
            "Cannot decode this Ogg audio file. The file may be damaged or its codec unsupported."
                .to_string()
        })?;
    let (track_id, codec_params) = {
        let track = format
            .default_track(TrackType::Audio)
            .ok_or_else(|| "No playable audio track found in this Ogg file.".to_string())?;
        let Some(CodecParameters::Audio(params)) = track.codec_params.clone() else {
            return Err("Unsupported audio codec in this Ogg file.".into());
        };
        (track.id, params)
    };
    let mut decoder = symphonia::default::get_codecs()
        .make_audio_decoder(&codec_params, &AudioDecoderOptions::default())
        .map_err(|_| {
            "Unsupported Ogg audio codec. Only Ogg Vorbis and Ogg FLAC are currently supported."
                .to_string()
        })?;

    let mut wav = vec![0u8; 44];
    let mut samples: Vec<i16> = Vec::new();
    let mut format_spec: Option<(u32, u16)> = None;

    loop {
        let packet = match format.next_packet() {
            Ok(Some(packet)) => packet,
            Ok(None) => break,
            Err(SymphoniaError::ResetRequired) => {
                decoder.reset();
                continue;
            }
            Err(_) => {
                return Err(
                    "Cannot decode this Ogg audio file. The file may be damaged or truncated."
                        .into(),
                );
            }
        };
        if packet.track_id != track_id {
            continue;
        }
        let decoded = match decoder.decode(&packet) {
            Ok(decoded) => decoded,
            Err(SymphoniaError::DecodeError(_)) if format_spec.is_some() => continue,
            Err(_) => {
                return Err(
                    "Cannot decode this Ogg audio file. The file may be damaged or its codec unsupported."
                        .into(),
                );
            }
        };
        let spec = decoded.spec();
        let rate = spec.rate();
        let channels = u16::try_from(spec.channels().count())
            .ok()
            .filter(|&c| c > 0)
            .ok_or_else(|| "Unsupported channel layout in this Ogg file.".to_string())?;
        if rate == 0 {
            return Err("Invalid sample rate in this Ogg file.".into());
        }
        match format_spec {
            None => format_spec = Some((rate, channels)),
            Some((prev_rate, prev_channels)) if prev_rate == rate && prev_channels == channels => {}
            Some(_) => break,
        }
        decoded.copy_to_vec_interleaved(&mut samples);
        let added_bytes = samples.len().saturating_mul(2);
        if (wav.len() - 44).saturating_add(added_bytes) > MAX_DECODED_PCM_BYTES {
            return Err("Decoded Ogg audio exceeds the 256 MiB playback limit.".into());
        }
        wav.reserve(added_bytes);
        for sample in &samples {
            wav.extend_from_slice(&sample.to_le_bytes());
        }
    }

    let (sample_rate, channels) = format_spec
        .ok_or_else(|| "Cannot decode this Ogg audio file. No audio frames found.".to_string())?;
    let pcm_bytes = u32::try_from(wav.len() - 44)
        .map_err(|_| "Decoded Ogg audio exceeds WAV size limit.".to_string())?;
    if pcm_bytes == 0 {
        return Err("Cannot decode this Ogg audio file. No audio samples found.".into());
    }
    let block_align = channels.saturating_mul(2);
    let byte_rate = sample_rate.saturating_mul(u32::from(block_align));
    let riff_size = 36u32
        .checked_add(pcm_bytes)
        .ok_or_else(|| "Decoded Ogg audio exceeds WAV size limit.".to_string())?;

    wav[0..4].copy_from_slice(b"RIFF");
    wav[4..8].copy_from_slice(&riff_size.to_le_bytes());
    wav[8..12].copy_from_slice(b"WAVE");
    wav[12..16].copy_from_slice(b"fmt ");
    wav[16..20].copy_from_slice(&16u32.to_le_bytes());
    wav[20..22].copy_from_slice(&1u16.to_le_bytes()); // PCM
    wav[22..24].copy_from_slice(&channels.to_le_bytes());
    wav[24..28].copy_from_slice(&sample_rate.to_le_bytes());
    wav[28..32].copy_from_slice(&byte_rate.to_le_bytes());
    wav[32..34].copy_from_slice(&block_align.to_le_bytes());
    wav[34..36].copy_from_slice(&16u16.to_le_bytes()); // bits per sample
    wav[36..40].copy_from_slice(b"data");
    wav[40..44].copy_from_slice(&pcm_bytes.to_le_bytes());
    Ok(wav)
}
pub fn prepare(path: &str, bytes: &[u8]) -> AudioPreview {
    let result = if bytes.is_empty() {
        Err("Audio file is empty.".into())
    } else if bytes.len() > MAX_AUDIO_BYTES {
        Err("Audio exceeds the 32 MiB preview limit.".into())
    } else {
        crate::preview::cache_audio(bytes)
    };
    let (asset, error) = match result {
        Ok(key) => (key, String::new()),
        Err(error) => (String::new(), error),
    };
    AudioPreview {
        asset,
        error,
        bytes: bytes.len(),
        format: std::path::Path::new(path)
            .extension()
            .unwrap_or_default()
            .to_string_lossy()
            .to_ascii_uppercase(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decode_hex(hex: &str) -> Vec<u8> {
        hex.as_bytes()
            .chunks_exact(2)
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect()
    }

    fn silent_ogg() -> Vec<u8> {
        decode_hex(concat!(
            "4f67675300020000000000000000097540ff0000000077c123bd011e01766f726269730000000001401f000000000000b03600000000000099014f67",
            "675300000000000000000000097540ff010000002495cf870b3fffffffffffffffffffb503766f726269730c0000004c61766636312e372e31303001",
            "0000001f000000656e636f6465723d4c61766336312e31392e313031206c6962766f726269730105766f726269731242435601000001000c52142125",
            "19534a630895525229051d63505b471d63d4394621641053884919a57b4f2a95584ac811525829451d534c534995529629451d631453482153d63165",
            "a173144b864909256c4dae74164be899639631461d63ce5a4a9d63d631451d63525249a173183a662564143a46c5e8627c303a95a24228bec7de52e9",
            "2d858a5b8abdd71a53eb2d84184b69c1086173edb5d5dc4a6ac518638c31c6c5e2532882d09055000001000040040142435601000a0000c2500c4551",
            "80d0905500400600800014457114c7711c479224cb024243560100400000020000288ee12892234992645996655996a67996a8b9aa2ffbae2eebaeed",
            "eaba0e8486ac0400c8000018862187de49cc90539049262955cc3908a1f50e39e51464d252c698628c51ce90530c31053186d0298510d44e39a50c22",
            "0843489d64ce204b3de8e062e738101ab22200880200008c418c21c690730c4a0621728e49c82044ce39299d944c4a28adb49649092d95d622e79c94",
            "4e4a26a5b41652cba494d6422b050000043800000458088586ac0800a20000108390524829c494624e318794528e29c79052cc39c598728c31e82054",
            "cc31c81c844829c518734e39e620640c2ae61c840c32010000010e0000011642a1212b02803801008324699aa569a268699a287aa6a8aaa228aaaae5",
            "79a6e999a6aa7aa2a9aaa6aabaaea9aaae6c799e697aa6a8aa9e29aaaaa9aaae6baaaaeb8aaa6acba6abdab6e9aab6eccab26ebbb2acdb9eaacab6a9",
            "bab26eaaae6dbbb26cebae2cdbbae479aaea99a6eb7aa6e9baaaebdab2eabab2ed99a6eb8aaa2bdba6ebcab2ebcab6adcab2ae6ba6e9baa2abdaaea9",
            "bab2edcaae6dbbb2acfba6ebeab6eacabaaecab2eedbb6aefbb2ad0bbbe8bab6aecaaeaeabb2acebb22debb66cdb42c9f354d5334dd7f54cd37555d7",
            "b56dd5756d5b334dd7355d579645d57565d595755d75655bf74cd3754d579565d35565599565dd7665579745d7b56d55967d5d75655f976dddf76559",
            "d77dd375755b9565db576559f7655df78559b77ddd53555b375d57d74dd7d57d5bd77d61b66ddf175d57d755d9d685559675dfd67d6598759d30baae",
            "aeabb6ecebaa2cebbeaeebc630ebba30acba6dfcaead0bc3abebc6b1ebbeaedcbe8f6adbbef0eab631bcba6e1cbbb01bbfedfbc6b1a9aa6d9baeabeb",
            "a62bebba6cebbe6febba718caeabebaa2cfbbaeacabe6febbaf0ebbe2f0ca3ebeaba2acbbab0dab2afcbba2e0cbbae1bc36adbc2eedaba70ccb22e0c",
            "b7ef2bc7af0b43d5b685e1d575a3abdbc66f0bc3d23776be000080010700800013ca40a1212b02803801000621081563102ac6208410520a21a45431",
            "0621630e4ac61c94104a492194d22ac620648e49c81c93104a68a994d04a28a5a5504a4ba194d6526a2da6d45a0ca1b4144a69ad94d25a6a29b6d452",
            "6c15631032e7a4648e4928a5b4564a6929734c4ac6a0a40e422aa5a4d24a49ad65ce49c9a0a3d23948a9a4d25249a9b5504a6ba194d64a4ab1a5d24a",
            "6dadc51a4a692da4d25a49a9b5d4526dadb55a23c620648c41c99c93524a49a994d25ae69c940e3a2a9983924a29a9959252ac9893d2412825838c4a",
            "49a5b5924a2ba194d64a4ab185525a6badd598524b3594925a49a9c5504a6badb51a532b358550520ba5b4164a69adb5566b6a2db650426ba1a4164b",
            "2a31b516636dadc5184a69ada4125b29a9c5165b8dadb558534b359692626cadd5d84a2d39d65a6b4a2dd6d2528cadb5985b4cb9c5586b0d25b4164a",
            "69ad94d25a4aadc5d65aada194d64a2ab195925a6cadd5d85a8c3594d2622929b5904a6cadb5585b6c35a696626cb1d558528b31c658734bb5d5945a",
            "8badb5584b2b35c6186b6e35e5520000c080030040800965a0d090950040140000600c638c41681472cc39298d52ce392725730e42082965ce410821",
            "a5ce3908a5b4d43907a19494422929a5145b2825a5d65a2c0000a0c0010020c0064d89c5010a0d59090044010020c628c51884c620a51883d018a314",
            "63102aa518730e42a51463ce41c81873ce41291963ce41272584104229a584104228a5940200000a1c0000026cd094581ca0d090150140140000600c",
            "620c31862074523a2911844c4a27a591125a0b2965964a8a25c6cc5a89adc4d84809ad85d6326b25c6d26246adc458622a0000ecc00100ecc0422834",
            "6425009007004018a31463ce39671062cc390821340831e61c84102ac69c730e42081563ce39072184ce39e720841042e79c73104208a183104208a5",
            "94d241082184524ae92084104229a574104208a194520a00002a70000008b05164738291a0424356020079000080314a392725a54629c620a4145ba3",
            "146310526aad620c424aadc558310621a5d662ec20a4d45a8cb57610526a2dc65a434aadc5586bce21a5d662ac35d7d45a8cb5e6dc7b6a2dc65a73ce",
            "b90000dc050700b0031b45362718092a346425009007004020a414638c398794628c31e79c434a31c69873ce29c61873ce39e714638c39e79c738c31",
            "e79c73ce39c69873ce39e79c73ce39e7a0839039e79c73d041e89c73ce39082174ce39e71c84100a00002a70000008b05164738291a04243560200e1",
            "0000803194524a29a594524aa8a394524a29a594520221a594524a29a594524a29a594524a29a594524a29a594524a29a594524a29a594524a29a594",
            "524a29a594524a29a594524a29a594524a29a594524a29a594524a29a594524a29a594524a29a594524a29a594524a29a594524a29a594524a29a594",
            "524a29a594524a2995524a29a594524a29a594524a29a50020df0a0700ff071b6758493a2b1c0d2e34642500100e000018c318848c392725a5863108",
            "a5744e4a4925358c4128a57312524a2983d05a6aa5a4d2524a198494620b2195945a0aa5b4566b29a9b594522829c51a4b4aa9a5d632e724a4925a4b",
            "adb6983907a5a4d65a6aadc510424ab1b5d6526bb175525249adb5d65a6d2da4945a6b2dc6d6626c25a5965a6ba9c5d65a4ca9b5165b4b2dc6d6624b",
            "adc5d8628b31c61a0b00e06e70008048b0718695a4b3c2d1e0424356020021010004324a39e79c8310420821528a31e7a08310420821444a31e69c83",
            "10420821848c31e72084104208a1949031e61c841042082184523ae72084504a09a594524ae71c84104208a594524a092184104228a594524a292184",
            "104a29a594524a292584104228a594524a29a584104228a594524a29a594104228a594524a29a594124208a194524a29a594524208a594524a29a594",
            "524a282184524a29a594524a092594524a29a594524a292194524a29a594524a29a5000080030700800023e824a3ca226c34e1c20310000000020002",
            "4c008101828251080284110800000000000800f80000480a80888868e60c0e10121416181a1c1e202224000000000000000000000000044f67675300",
            "044006000000000000097540ff02000000965557470801010101010101010000000000000000"
        ))
    }

    #[test]
    fn ogg_paths_and_vorbis_decoding_produce_valid_wav() {
        assert!(supported_path("voice.ogg"));
        assert!(supported_path("VOICE.OGG"));
        assert!(supported_path("clip.oga"));

        let ogg = silent_ogg();
        assert!(is_ogg(&ogg));
        let wav = decode_ogg_to_wav(&ogg).unwrap();
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        let channels = u16::from_le_bytes([wav[22], wav[23]]);
        let sample_rate = u32::from_le_bytes([wav[24], wav[25], wav[26], wav[27]]);
        let data_bytes = u32::from_le_bytes([wav[40], wav[41], wav[42], wav[43]]);
        assert_eq!(channels, 1);
        assert_eq!(sample_rate, 8000);
        assert_eq!(data_bytes as usize, wav.len() - 44);
        assert!(data_bytes > 0);

        assert!(decode_ogg_to_wav(b"OggSinvalid").is_err());
    }
}
