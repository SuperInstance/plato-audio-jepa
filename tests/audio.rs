use plato_audio_jepa::*;

#[test]
fn test_compute_spectrum_dc_signal() {
    // DC signal (constant) should have all energy in bin 0
    let samples = vec![1.0f32; 64];
    let spectrum = compute_spectrum(&samples);
    assert_eq!(spectrum.len(), 16);
    assert!(
        spectrum[0] > 0.9,
        "DC bin should be dominant, got {}",
        spectrum[0]
    );
    for (k, _) in spectrum.iter().enumerate().skip(1) {
        assert!(
            spectrum[k] < 0.01,
            "higher bins should be near 0, bin {k} = {}",
            spectrum[k]
        );
    }
}

#[test]
fn test_compute_spectrum_empty() {
    let spectrum = compute_spectrum(&[]);
    assert_eq!(spectrum.len(), 16);
    assert!(spectrum.iter().all(|&m| m < 1e-6));
}

#[test]
fn test_compute_spectral_centroid_single_bin() {
    let spectrum = vec![0.0, 1.0, 0.0, 0.0];
    let centroid = compute_spectral_centroid(&spectrum);
    assert!(
        (centroid - 1.0).abs() < 1e-6,
        "centroid should be 1.0, got {centroid}"
    );
}

#[test]
fn test_compute_spectral_centroid_empty() {
    assert_eq!(compute_spectral_centroid(&[]), 0.0);
}

#[test]
fn test_compute_spectral_centroid_flat() {
    let spectrum = vec![1.0; 8];
    let centroid = compute_spectral_centroid(&spectrum);
    let expected = (0.0 + 1.0 + 2.0 + 3.0 + 4.0 + 5.0 + 6.0 + 7.0) / 8.0;
    assert!(
        (centroid - expected).abs() < 1e-6,
        "expected {expected}, got {centroid}"
    );
}

#[test]
fn test_compute_band_energy_basic() {
    let spectrum = vec![1.0, 2.0, 3.0, 4.0, 5.0];
    let energy = compute_band_energy(&spectrum, 1, 4);
    let expected = 4.0 + 9.0 + 16.0; // 2^2 + 3^2 + 4^2
    assert!(
        (energy - expected).abs() < 1e-6,
        "expected {expected}, got {energy}"
    );
}

#[test]
fn test_compute_band_energy_out_of_range() {
    let spectrum = vec![1.0, 2.0];
    let energy = compute_band_energy(&spectrum, 5, 10);
    assert_eq!(energy, 0.0);
}

#[test]
fn test_compute_onset_rate_empty() {
    assert_eq!(compute_onset_rate(&[]), 0.0);
    assert_eq!(compute_onset_rate(&[0.5]), 0.0);
}

#[test]
fn test_compute_onset_rate_no_onsets() {
    let history = vec![0.1, 0.1, 0.1, 0.1];
    let rate = compute_onset_rate(&history);
    assert_eq!(rate, 0.0);
}

#[test]
fn test_compute_onset_rate_with_onsets() {
    let history = vec![0.0, 0.5, 0.0, 0.6, 0.0, 0.5];
    let rate = compute_onset_rate(&history);
    // Three onsets out of 5 intervals
    let expected = 3.0 / 5.0;
    assert!(
        (rate - expected).abs() < 1e-6,
        "expected {expected}, got {rate}"
    );
}

#[test]
fn test_detect_rhythm_empty() {
    assert_eq!(detect_rhythm(&[], 10.0), 0.0);
    assert_eq!(detect_rhythm(&[0.5], 10.0), 0.0);
}

#[test]
fn test_detect_rhythm_simple_beat() {
    // Simulate a volume envelope at ~2 Hz (120 BPM) with sample_rate=10
    let mut history = vec![0.0f32; 40];
    // Peaks every 5 samples
    for i in 0..8 {
        history[i * 5] = 0.8;
    }
    let bpm = detect_rhythm(&history, 10.0);
    // Period = 5 samples / 10 samples_per_sec = 0.5 sec → 120 BPM
    assert!(bpm > 100.0 && bpm < 140.0, "expected ~120 BPM, got {bpm}");
}

#[test]
fn test_audio_state_roundtrip() {
    let state = RoomAudioState {
        volume: 0.5,
        dominant_frequency: 0.3,
        spectral_centroid: 4.5,
        anomaly_score: 0.1,
        band_energies: [0.1, 0.2, 0.3, 0.4],
        temporal_patterns: [0.5, 0.6, 0.7, 0.8],
        reserved: [0.0; 4],
    };
    let v = state.to_vector();
    let restored = RoomAudioState::from_vector(&v);
    assert!((restored.volume - 0.5).abs() < 1e-6);
    assert!((restored.dominant_frequency - 0.3).abs() < 1e-6);
    assert!((restored.spectral_centroid - 4.5).abs() < 1e-6);
    assert_eq!(restored.band_energies, [0.1, 0.2, 0.3, 0.4]);
    assert_eq!(restored.temporal_patterns, [0.5, 0.6, 0.7, 0.8]);
}

#[test]
fn test_audio_state_to_tile() {
    let state = RoomAudioState {
        volume: 0.7,
        dominant_frequency: 0.4,
        spectral_centroid: 3.0,
        anomaly_score: 0.2,
        band_energies: [0.0; 4],
        temporal_patterns: [0.0; 4],
        reserved: [0.0; 4],
    };
    let tile = audio_state_to_tile(&state);
    assert!((tile.volume - 0.7).abs() < 1e-6);
    assert!((tile.dominant_frequency - 0.4).abs() < 1e-6);
    assert!((tile.spectral_centroid - 3.0).abs() < 1e-6);
    assert!((tile.anomaly - 0.2).abs() < 1e-6);
}

#[test]
fn test_audio_deadband_first_spectrum() {
    let mut db = AudioDeadband::new(0.05);
    let s = vec![0.5; 16];
    assert!(db.should_process(&s));
}

#[test]
fn test_audio_deadband_no_change() {
    let mut db = AudioDeadband::new(0.05);
    let s = vec![0.5; 16];
    assert!(db.should_process(&s));
    assert!(
        !db.should_process(&s),
        "identical spectrum should not reprocess"
    );
}

#[test]
fn test_audio_deadband_with_change() {
    let mut db = AudioDeadband::new(0.05);
    let s1 = vec![0.5; 16];
    let s2 = vec![1.0; 16];
    assert!(db.should_process(&s1));
    assert!(db.should_process(&s2), "changed spectrum should process");
}

/// Band energies by a plain DFT: 16 equal bands from 0 to half the sample rate.
fn slow_bands(samples: &[f32]) -> Vec<f64> {
    let n = samples.len();
    let mut power = [0.0f64; 16];
    for k in 0..=n / 2 {
        let (mut re, mut im) = (0.0f64, 0.0f64);
        for (i, &s) in samples.iter().enumerate() {
            let a = -std::f64::consts::TAU * (k * i) as f64 / n as f64;
            re += f64::from(s) * a.cos();
            im += f64::from(s) * a.sin();
        }
        power[(k * 32 / n).min(15)] += (re * re + im * im) / (n * n) as f64;
    }
    power.iter().map(|p| p.sqrt()).collect()
}

#[test]
fn test_spectrum_matches_plain_dft() {
    let mut seed = 3u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 40) as f32 / (1u64 << 23) as f32 - 1.0
    };
    for n in [1usize, 2, 5, 31, 32, 64, 257, 1000, 1024] {
        let samples: Vec<f32> = (0..n).map(|_| next()).collect();
        for (got, want) in compute_spectrum(&samples).iter().zip(slow_bands(&samples)) {
            assert!((f64::from(*got) - want).abs() < 1e-5, "n={n}: {got} {want}");
        }
    }
}

#[test]
fn test_high_tone_is_heard() {
    // 100 cycles in 1024 samples: 1562.5 Hz at 16 kHz.
    let tone: Vec<f32> = (0..1024)
        .map(|i| (std::f32::consts::TAU * 100.0 * i as f32 / 1024.0).sin())
        .collect();
    let mut deadband = AudioDeadband::default();
    assert!(deadband.should_process(&compute_spectrum(&vec![0.0; 1024])));
    let spectrum = compute_spectrum(&tone);
    assert!((spectrum[3] - 0.5).abs() < 1e-3, "{spectrum:?}");
    assert!(deadband.should_process(&spectrum));
    // A long recording is cut into frames and gives the same picture.
    let long = tone.repeat(64);
    assert!((compute_spectrum(&long)[3] - 0.5).abs() < 1e-3);
}

#[test]
fn test_deadband_does_not_hide_bad_or_resized_input() {
    let mut deadband = AudioDeadband::default();
    assert!(deadband.should_process(&[0.5; 16]));
    assert!(
        deadband.should_process(&[0.5; 8]),
        "other length is a change"
    );
    let bad = compute_spectrum(&[0.0, f32::NAN, 0.0]);
    assert!(bad.iter().all(|m| m.is_nan()));
    assert!(deadband.should_process(&bad));
    // The bad chunk is not kept as the reference.
    assert!(!deadband.should_process(&[0.5; 8]));
    let mut broken = AudioDeadband::new(f64::NAN);
    assert!(broken.should_process(&[0.5; 16]));
    assert!(broken.should_process(&[0.5; 16]));
}

#[test]
fn test_tile_has_a_time() {
    assert!(audio_state_to_tile(&RoomAudioState::default()).timestamp > 0);
}
