use shared::VISION_OUT_ADDR;

#[derive(Debug, Clone)]
pub struct VisionConfig {
    pub output_addr: String,
    pub mock_fps: u32,
}

impl VisionConfig {
    pub fn from_env() -> Self {
        let output_addr =
            std::env::var("VISION_OUTPUT_ADDR").unwrap_or_else(|_| VISION_OUT_ADDR.to_string());

        let mock_fps = std::env::var("VISION_MOCK_FPS")
            .ok()
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(10)
            .max(1);

        Self {
            output_addr,
            mock_fps,
        }
    }
}
