use flutter_rust_bridge::frb;

#[frb(sync)]
pub fn test_connection() -> String {
    "Rust engine connected".to_string()
}

#[frb(sync)]
pub fn detect_pitch(samples: Vec<f32>, sample_rate: i32) -> Option<f32> {
    crate::yin::yin_pitch(&samples, sample_rate as u32, 0.15).map(|p| p.freq_hz)
}
