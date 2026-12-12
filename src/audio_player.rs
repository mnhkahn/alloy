//! A single native player: switching versions always releases the previous audio.
use gpui_rhai::{CapabilityHandler, SubscriptionCapabilityHandler, SubscriptionWork, UiValue};
use serde_json::json;
use std::{
    sync::{Arc, Condvar, Mutex},
    time::Duration,
};

#[cfg(target_os = "macos")]
unsafe extern "C" {
    fn alloy_audio_create(bytes: *const u8, length: usize) -> usize;
    fn alloy_audio_destroy(handle: usize);
    fn alloy_audio_play(handle: usize) -> i32;
    fn alloy_audio_pause(handle: usize);
    fn alloy_audio_rewind(handle: usize);
    fn alloy_audio_playing(handle: usize) -> i32;
    fn alloy_audio_position(handle: usize) -> f64;
    fn alloy_audio_duration(handle: usize) -> f64;
}
#[derive(Default)]
struct AudioState {
    handle: usize,
    asset: String,
    closed: bool,
}
impl AudioState {
    fn stop(&mut self) {
        #[cfg(target_os = "macos")]
        if self.handle != 0 {
            unsafe {
                alloy_audio_destroy(self.handle);
            }
        }
        self.handle = 0;
        self.asset.clear();
    }
    fn snapshot(&self) -> (bool, UiValue) {
        let (mut playing, mut position, mut duration) = (false, 0.0, 0.0);
        #[cfg(target_os = "macos")]
        if self.handle != 0 {
            unsafe {
                playing = alloy_audio_playing(self.handle) != 0;
                position = alloy_audio_position(self.handle);
                duration = alloy_audio_duration(self.handle);
            }
        }
        (
            playing,
            crate::bridge::to_ui(
                json!({"asset":self.asset,"playing":playing,"position":position,"duration":duration}),
            ),
        )
    }
}
impl Drop for AudioState {
    fn drop(&mut self) {
        self.stop();
    }
}
#[derive(Clone, Default)]
pub struct AudioPlayer {
    shared: Arc<(Mutex<AudioState>, Condvar)>,
}
impl CapabilityHandler for AudioPlayer {
    fn call(&mut self, method: &str, input: UiValue) -> Result<UiValue, String> {
        if !matches!(method, "status" | "stop" | "toggle" | "restart") {
            return Err("Unknown audio method".into());
        }
        let (lock, changed) = &*self.shared;
        let mut state = lock.lock().map_err(|e| e.to_string())?;
        if method == "stop" {
            state.stop();
        }
        #[cfg(target_os = "macos")]
        if matches!(method, "toggle" | "restart") {
            let UiValue::String(asset) = input else {
                return Err("Expected audio asset".into());
            };
            if !asset.starts_with("audio-") {
                return Err("Invalid audio asset".into());
            }
            if state.asset != asset {
                state.stop();
                let (_, bytes) = alloy::preview::load_asset(&asset)?;
                let playable = if alloy::audio::is_ogg(&bytes) {
                    alloy::audio::decode_ogg_to_wav(&bytes)?
                } else {
                    bytes
                };
                state.handle = unsafe { alloy_audio_create(playable.as_ptr(), playable.len()) };
                if state.handle == 0 {
                    return Err("Cannot decode this audio file. The file may be damaged or its codec unsupported.".into());
                }
                state.asset = asset;
            }
            unsafe {
                if method == "restart" {
                    alloy_audio_rewind(state.handle);
                }
                if method == "toggle" && alloy_audio_playing(state.handle) != 0 {
                    alloy_audio_pause(state.handle);
                } else if alloy_audio_play(state.handle) == 0 {
                    return Err("Cannot start audio playback.".into());
                }
            }
        }
        #[cfg(not(target_os = "macos"))]
        if matches!(method, "toggle" | "restart") {
            let _ = input;
            return Err("Audio playback is available on macOS.".into());
        }
        let (_, status) = state.snapshot();
        drop(state);
        if method != "status" {
            changed.notify_all();
        }
        Ok(status)
    }
}
impl SubscriptionCapabilityHandler for AudioPlayer {
    fn subscribe(&mut self, method: &str, _input: UiValue) -> Result<SubscriptionWork, String> {
        if method != "subscribe" {
            return Err("Unknown audio subscription method".into());
        }
        let shared = self.shared.clone();
        Ok(SubscriptionWork::new(move |emitter| {
            let (lock, changed) = &*shared;
            let mut was_playing = false;
            loop {
                if emitter.close_reason().is_some() {
                    break;
                }
                let (playing, snapshot) = {
                    let Ok(state) = lock.lock() else {
                        break;
                    };
                    if state.closed {
                        break;
                    }
                    let (playing, snapshot) = state.snapshot();
                    if !playing && !was_playing {
                        let _ = changed.wait_timeout(state, Duration::from_millis(250));
                        continue;
                    }
                    (playing, snapshot)
                };
                if emitter.emit_blocking(snapshot).is_err() {
                    break;
                }
                was_playing = playing;
                if playing {
                    let Ok(state) = lock.lock() else {
                        break;
                    };
                    if state.closed || emitter.close_reason().is_some() {
                        break;
                    }
                    let _ = changed.wait_timeout(state, Duration::from_millis(250));
                }
            }
        }))
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;
    fn silent_wav() -> Vec<u8> {
        let mut bytes = b"RIFF".to_vec();
        bytes.extend(16036u32.to_le_bytes());
        bytes.extend(b"WAVEfmt ");
        bytes.extend(16u32.to_le_bytes());
        bytes.extend(1u16.to_le_bytes()); // PCM
        bytes.extend(1u16.to_le_bytes()); // mono
        bytes.extend(8000u32.to_le_bytes());
        bytes.extend(16000u32.to_le_bytes());
        bytes.extend(2u16.to_le_bytes());
        bytes.extend(16u16.to_le_bytes());
        bytes.extend(b"data");
        bytes.extend(16000u32.to_le_bytes());
        bytes.resize(16044, 0);
        bytes
    }
    #[test]
    fn native_decoder_reads_duration_and_rejects_corrupt_audio() {
        let bytes = silent_wav();
        unsafe {
            let handle = alloy_audio_create(bytes.as_ptr(), bytes.len());
            assert_ne!(handle, 0);
            assert!((alloy_audio_duration(handle) - 1.0).abs() < 0.01);
            assert_eq!(alloy_audio_playing(handle), 0);
            alloy_audio_rewind(handle);
            assert_eq!(alloy_audio_position(handle), 0.0);
            alloy_audio_destroy(handle);
            assert_eq!(alloy_audio_create(b"invalid".as_ptr(), 7), 0);
        }
    }
    #[test]
    fn silent_playback_can_pause_restart_switch_and_stop() {
        let wav = silent_wav();
        let asset = alloy::audio::prepare("test.wav", &wav).asset;
        let mut player = AudioPlayer::default();
        let status = |player: &mut AudioPlayer| {
            let UiValue::Map(fields) = player.call("status", UiValue::Null).unwrap() else {
                panic!("expected audio status");
            };
            fields
        };
        player
            .call("toggle", UiValue::String(asset.clone()))
            .unwrap();
        assert_eq!(status(&mut player)["playing"], UiValue::Bool(true));
        player
            .call("toggle", UiValue::String(asset.clone()))
            .unwrap();
        assert_eq!(status(&mut player)["playing"], UiValue::Bool(false));
        player
            .call("restart", UiValue::String(asset.clone()))
            .unwrap();
        assert_eq!(status(&mut player)["playing"], UiValue::Bool(true));
        let invalid = alloy::audio::prepare("bad.mp3", b"invalid").asset;
        assert!(player.call("toggle", UiValue::String(invalid)).is_err());
        assert_eq!(status(&mut player)["asset"], UiValue::String(String::new()));
        player.call("toggle", UiValue::String(asset)).unwrap();
        player.call("stop", UiValue::Null).unwrap();
        assert_eq!(status(&mut player)["asset"], UiValue::String(String::new()));
        assert_eq!(status(&mut player)["playing"], UiValue::Bool(false));
    }

    #[test]
    fn ogg_playback_decodes_and_plays_in_native_player() {
        let hex = concat!(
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
        );
        let ogg: Vec<u8> = hex
            .as_bytes()
            .chunks_exact(2)
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect();
        let preview = alloy::audio::prepare("test.ogg", &ogg);
        assert_eq!(preview.format, "OGG");
        assert!(preview.error.is_empty());

        let mut player = AudioPlayer::default();
        let UiValue::Map(fields) = player
            .call("toggle", UiValue::String(preview.asset.clone()))
            .unwrap()
        else {
            panic!("expected audio status");
        };
        assert_eq!(fields["playing"], UiValue::Bool(true));
        let UiValue::Float(duration) = fields["duration"] else {
            panic!("expected float duration");
        };
        assert!(
            (duration - 0.2).abs() < 0.05,
            "unexpected duration: {duration}"
        );
        player.call("stop", UiValue::Null).unwrap();

        let bad_ogg = alloy::audio::prepare("bad.ogg", b"OggSbroken").asset;
        assert!(player.call("toggle", UiValue::String(bad_ogg)).is_err());
    }
}
