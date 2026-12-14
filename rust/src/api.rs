use flutter_rust_bridge::frb;

#[frb(sync)]
pub fn test_connection() -> String {
    "Rust engine connected".to_string()
}

#[frb(sync)]
pub fn detect_pitch(samples: Vec<f32>, sample_rate: i32) -> Option<f32> {
    // Temp. Later code YIN/MPM there
    if samples.is_empty() {
        return None;
    }
    Some(440.0)
}
