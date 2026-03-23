use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::domain::asset::AssetKind;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProbeData {
    pub format: ProbeFormat,
    pub streams: Vec<ProbeStream>,
    pub raw_json: Value,
    pub warnings: Vec<String>,
}

impl ProbeData {
    pub fn primary_kind(&self) -> AssetKind {
        // FFprobe reports still images (PNG, JPEG, WebP, etc.) as having a
        // single "video" stream. Detect images by checking the format name
        // or by the absence of duration with a known image codec.
        if self.is_still_image() {
            return AssetKind::Image;
        }

        self.streams
            .iter()
            .find_map(|stream| match stream.codec_type.as_deref() {
                Some("video") => Some(AssetKind::Video),
                Some("audio") => Some(AssetKind::Audio),
                _ => None,
            })
            .unwrap_or_else(|| {
                if self.format.format_name.contains("image") {
                    AssetKind::Image
                } else {
                    AssetKind::Unknown
                }
            })
    }

    fn is_still_image(&self) -> bool {
        const IMAGE_FORMATS: &[&str] = &[
            "png_pipe", "image2", "jpeg_pipe", "webp_pipe", "bmp_pipe",
            "tiff_pipe", "gif", "svg_pipe", "ico",
        ];
        const IMAGE_CODECS: &[&str] = &[
            "png", "mjpeg", "webp", "bmp", "tiff", "gif", "svg", "ico",
        ];

        // Check format name
        let format = &self.format.format_name;
        if IMAGE_FORMATS.iter().any(|f| format.contains(f)) {
            return true;
        }

        // Single "video" stream with an image codec and no meaningful duration
        let video_streams: Vec<_> = self
            .streams
            .iter()
            .filter(|s| s.codec_type.as_deref() == Some("video"))
            .collect();
        let audio_streams = self
            .streams
            .iter()
            .any(|s| s.codec_type.as_deref() == Some("audio"));

        if video_streams.len() == 1 && !audio_streams {
            if let Some(codec) = &video_streams[0].codec_name {
                let codec_lower = codec.to_lowercase();
                if IMAGE_CODECS.iter().any(|c| codec_lower == *c) {
                    return true;
                }
            }
            // No duration means it's likely a still image
            if self.format.duration.is_none() || self.format.duration == Some(0.0) {
                return true;
            }
        }

        false
    }

    pub fn primary_video_stream(&self) -> Option<&ProbeStream> {
        self.streams
            .iter()
            .find(|stream| stream.codec_type.as_deref() == Some("video"))
    }

    pub fn duration_seconds(&self) -> Option<f64> {
        self.format.duration
    }

    pub fn summary_rows(&self) -> Vec<(String, String)> {
        let mut rows = Vec::new();
        rows.push(("Container".into(), self.format.format_name.clone()));
        if let Some(duration) = self.format.duration {
            rows.push(("Duration".into(), format!("{duration:.2}s")));
        }
        if let Some(bit_rate) = self.format.bit_rate {
            rows.push(("Bitrate".into(), format_bitrate(bit_rate)));
        }
        if let Some(video) = self.primary_video_stream() {
            if let (Some(width), Some(height)) = (video.width, video.height) {
                rows.push(("Resolution".into(), format!("{width}x{height}")));
            }
            if let Some(codec) = &video.codec_name {
                rows.push(("Video codec".into(), codec.clone()));
            }
            if let Some(rate) = video.display_frame_rate() {
                rows.push(("Frame rate".into(), rate));
            }
            if let Some(pix_fmt) = &video.pix_fmt {
                rows.push(("Pixel format".into(), pix_fmt.clone()));
            }
            if let Some(color) = video.color_summary() {
                rows.push(("Color".into(), color));
            }
        }
        if let Some(audio) = self
            .streams
            .iter()
            .find(|stream| stream.codec_type.as_deref() == Some("audio"))
        {
            if let Some(codec) = &audio.codec_name {
                rows.push(("Audio codec".into(), codec.clone()));
            }
            if let Some(sample_rate) = audio.sample_rate {
                rows.push(("Sample rate".into(), format!("{sample_rate} Hz")));
            }
            if let Some(channels) = audio.channels {
                rows.push(("Channels".into(), channels.to_string()));
            }
        }
        rows
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProbeFormat {
    pub filename: Option<String>,
    pub format_name: String,
    pub format_long_name: Option<String>,
    pub duration: Option<f64>,
    pub bit_rate: Option<u64>,
    pub size: Option<u64>,
    pub tags: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProbeStream {
    pub index: usize,
    pub codec_type: Option<String>,
    pub codec_name: Option<String>,
    pub codec_long_name: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub sample_rate: Option<u32>,
    pub channels: Option<u32>,
    pub pix_fmt: Option<String>,
    pub color_space: Option<String>,
    pub color_transfer: Option<String>,
    pub color_primaries: Option<String>,
    pub avg_frame_rate: Option<String>,
    pub r_frame_rate: Option<String>,
    pub bit_rate: Option<u64>,
    pub duration: Option<f64>,
}

impl ProbeStream {
    pub fn display_frame_rate(&self) -> Option<String> {
        self.avg_frame_rate
            .as_deref()
            .filter(|rate| *rate != "0/0")
            .or(self.r_frame_rate.as_deref())
            .and_then(parse_ratio)
            .map(|value| format!("{value:.2} fps"))
    }

    pub fn color_summary(&self) -> Option<String> {
        let mut parts = Vec::new();
        if let Some(value) = &self.color_space {
            parts.push(value.clone());
        }
        if let Some(value) = &self.color_transfer {
            parts.push(value.clone());
        }
        if let Some(value) = &self.color_primaries {
            parts.push(value.clone());
        }
        (!parts.is_empty()).then(|| parts.join(" / "))
    }
}

#[derive(Debug, Deserialize)]
pub struct RawProbeOutput {
    #[serde(default)]
    pub format: RawFormat,
    #[serde(default)]
    pub streams: Vec<RawStream>,
}

#[derive(Debug, Deserialize, Default)]
pub struct RawFormat {
    pub filename: Option<String>,
    #[serde(default)]
    pub format_name: String,
    pub format_long_name: Option<String>,
    pub duration: Option<String>,
    pub bit_rate: Option<String>,
    pub size: Option<String>,
    #[serde(default)]
    pub tags: HashMap<String, String>,
}

#[derive(Debug, Deserialize, Default)]
pub struct RawStream {
    #[serde(default)]
    pub index: usize,
    pub codec_type: Option<String>,
    pub codec_name: Option<String>,
    pub codec_long_name: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub sample_rate: Option<String>,
    pub channels: Option<u32>,
    pub pix_fmt: Option<String>,
    pub color_space: Option<String>,
    pub color_transfer: Option<String>,
    pub color_primaries: Option<String>,
    pub avg_frame_rate: Option<String>,
    pub r_frame_rate: Option<String>,
    pub bit_rate: Option<String>,
    pub duration: Option<String>,
}

impl From<(RawProbeOutput, Value)> for ProbeData {
    fn from((raw, raw_json): (RawProbeOutput, Value)) -> Self {
        let format = ProbeFormat {
            filename: raw.format.filename,
            format_name: raw.format.format_name,
            format_long_name: raw.format.format_long_name,
            duration: raw.format.duration.and_then(|value| value.parse().ok()),
            bit_rate: raw.format.bit_rate.and_then(|value| value.parse().ok()),
            size: raw.format.size.and_then(|value| value.parse().ok()),
            tags: raw.format.tags,
        };
        let streams = raw
            .streams
            .into_iter()
            .map(|stream| ProbeStream {
                index: stream.index,
                codec_type: stream.codec_type,
                codec_name: stream.codec_name,
                codec_long_name: stream.codec_long_name,
                width: stream.width,
                height: stream.height,
                sample_rate: stream.sample_rate.and_then(|value| value.parse().ok()),
                channels: stream.channels,
                pix_fmt: stream.pix_fmt,
                color_space: stream.color_space,
                color_transfer: stream.color_transfer,
                color_primaries: stream.color_primaries,
                avg_frame_rate: stream.avg_frame_rate,
                r_frame_rate: stream.r_frame_rate,
                bit_rate: stream.bit_rate.and_then(|value| value.parse().ok()),
                duration: stream.duration.and_then(|value| value.parse().ok()),
            })
            .collect::<Vec<_>>();

        let mut warnings = Vec::new();
        if format.duration.is_none() {
            warnings.push("Unknown duration".into());
        }
        if streams
            .iter()
            .any(|stream| stream.avg_frame_rate.as_deref() == Some("0/0"))
        {
            warnings.push("Variable or unknown frame rate".into());
        }
        if streams
            .iter()
            .all(|stream| stream.codec_type.as_deref() != Some("audio"))
        {
            warnings.push("No audio stream detected".into());
        }
        if streams
            .iter()
            .any(|stream| matches!(stream.pix_fmt.as_deref(), Some("yuvj420p" | "pal8")))
        {
            warnings.push("Unusual pixel format may require re-encode".into());
        }

        ProbeData {
            format,
            streams,
            raw_json,
            warnings,
        }
    }
}

fn parse_ratio(value: &str) -> Option<f64> {
    let (numerator, denominator) = value.split_once('/')?;
    let numerator = numerator.parse::<f64>().ok()?;
    let denominator = denominator.parse::<f64>().ok()?;
    if denominator == 0.0 {
        return None;
    }
    Some(numerator / denominator)
}

fn format_bitrate(bit_rate: u64) -> String {
    if bit_rate >= 1_000_000 {
        format!("{:.2} Mbps", bit_rate as f64 / 1_000_000.0)
    } else if bit_rate >= 1_000 {
        format!("{:.2} Kbps", bit_rate as f64 / 1_000.0)
    } else {
        format!("{bit_rate} bps")
    }
}
