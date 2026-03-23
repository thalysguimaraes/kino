use anyhow::Result;
use keyring::Entry;

const SERVICE_NAME: &str = "ffmpeg-tui";
const API_KEY_NAME: &str = "gemini_api_key";

pub fn load_gemini_api_key() -> Option<String> {
    std::env::var("GEMINI_API_KEY").ok().or_else(|| {
        Entry::new(SERVICE_NAME, API_KEY_NAME)
            .ok()?
            .get_password()
            .ok()
    })
}

#[allow(dead_code)]
pub fn store_gemini_api_key(value: &str) -> Result<()> {
    let entry = Entry::new(SERVICE_NAME, API_KEY_NAME)?;
    entry.set_password(value)?;
    Ok(())
}
