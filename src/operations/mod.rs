pub mod audio_extract;
pub mod convert;
pub mod crop;
pub mod extract_frames;
pub mod gif;
pub mod image_sequence;
pub mod remux;
pub mod resize;
pub mod slideshow;
pub mod thumbnail;
pub mod trim;

use std::path::{Path, PathBuf};

use crate::domain::{
    asset::MediaAsset,
    job::CommandPlan,
    operation::{OperationContext, OperationDefinition, shell_display, with_common_prefix},
};

pub fn registry() -> Vec<OperationDefinition> {
    let mut definitions = Vec::new();
    definitions.push(convert::definition());
    definitions.push(remux::definition());
    definitions.push(resize::definition());
    definitions.push(crop::definition());
    definitions.push(trim::definition());
    definitions.extend(extract_frames::definitions());
    definitions.push(thumbnail::definition());
    definitions.push(image_sequence::definition());
    definitions.push(slideshow::definition());
    definitions.extend(audio_extract::definitions());
    definitions.push(gif::definition());
    definitions
}

pub fn default_output(asset: &MediaAsset, suffix: &str, extension: &str) -> PathBuf {
    let stem = asset
        .path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("output");
    let file_name = if suffix.is_empty() {
        format!("{stem}.{extension}")
    } else {
        format!("{stem}_{suffix}.{extension}")
    };
    asset
        .path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(file_name)
}

pub fn standard_plan(
    context: &OperationContext,
    mut args: Vec<String>,
    output_paths: Vec<PathBuf>,
    reencode: bool,
    estimated_dimensions: Option<(u32, u32)>,
    warnings: Vec<String>,
) -> CommandPlan {
    let mut command_args = vec![
        "-hide_banner".to_string(),
        "-progress".to_string(),
        "pipe:1".to_string(),
        "-nostats".to_string(),
    ];
    command_args.append(&mut args);
    let command_args = with_common_prefix(context, command_args);
    CommandPlan {
        program: context.ffmpeg_bin.clone(),
        display: shell_display(&context.ffmpeg_bin, &command_args),
        args: command_args,
        output_paths,
        reencode,
        estimated_dimensions,
        warnings,
    }
}

#[cfg(test)]
mod tests {
    use std::{collections::BTreeMap, path::PathBuf};

    use crate::domain::{
        asset::{AssetKind, MediaAsset},
        operation::{OperationContext, OverwriteMode},
    };

    use super::{remux, resize};

    fn context_with_asset(path: &str, kind: AssetKind) -> OperationContext {
        let asset = MediaAsset {
            id: uuid::Uuid::new_v4(),
            path: PathBuf::from(path),
            kind,
            probe: None,
        };
        OperationContext {
            ffmpeg_bin: PathBuf::from("ffmpeg"),
            cwd: PathBuf::from("."),
            asset,
            overwrite_mode: OverwriteMode::Ask,
        }
    }

    #[test]
    fn resize_builds_scale_filter_and_dimensions() {
        let definition = resize::definition();
        let context = context_with_asset("clip.mp4", AssetKind::Video);
        let values = BTreeMap::from([
            ("dimensions".to_string(), "1920x1080".to_string()),
            ("fit".to_string(), "true".to_string()),
            ("output_ext".to_string(), "mp4".to_string()),
            ("output_path".to_string(), String::new()),
        ]);
        let job = definition.build_job(&context, &values).expect("build job");
        assert!(
            job.command
                .display
                .contains("scale=1920:1080:force_original_aspect_ratio=decrease")
        );
        assert_eq!(job.command.estimated_dimensions, Some((1920, 1080)));
    }

    #[test]
    fn remux_uses_stream_copy() {
        let definition = remux::definition();
        let context = context_with_asset("clip.mov", AssetKind::Video);
        let values = BTreeMap::from([
            ("container".to_string(), "mkv".to_string()),
            ("output_path".to_string(), String::new()),
        ]);
        let job = definition.build_job(&context, &values).expect("build job");
        assert!(job.command.display.contains("-c copy"));
        assert!(!job.command.reencode);
    }
}
