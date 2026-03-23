use anyhow::Result;

use crate::{
    domain::operation::{
        FieldType, InputSupport, OperationCategory, OperationContext, OperationDefinition,
        OperationField, OperationValues, output_path,
    },
    operations::{default_output, standard_plan},
};

const FIELDS: &[OperationField] = &[
    OperationField {
        key: "target_ext",
        label: "Target extension",
        help: "Container or image extension to export",
        field_type: FieldType::Choice(&["png", "jpg", "webp", "tiff", "bmp", "mp4", "mkv", "mov", "webm"]),
        default_value: "png",
    },
    OperationField {
        key: "video_codec",
        label: "Video codec",
        help: "Use copy to preserve existing encoded video when valid",
        field_type: FieldType::Choice(&["libx264", "libx265", "libvpx-vp9", "copy"]),
        default_value: "libx264",
    },
    OperationField {
        key: "audio_codec",
        label: "Audio codec",
        help: "Use copy to preserve audio when valid",
        field_type: FieldType::Choice(&["aac", "opus", "mp3", "copy", "none"]),
        default_value: "aac",
    },
    OperationField {
        key: "output_path",
        label: "Output path",
        help: "Leave blank to use a sibling file",
        field_type: FieldType::Path,
        default_value: "",
    },
];

pub fn definition() -> OperationDefinition {
    OperationDefinition {
        id: "convert",
        label: "Convert",
        category: OperationCategory::Video,
        supported_inputs: &[InputSupport::AnyFile],
        fields: FIELDS,
        builder,
    }
}

fn builder(
    context: &OperationContext,
    values: &OperationValues,
) -> Result<crate::domain::job::CommandPlan> {
    use crate::domain::asset::AssetKind;

    let is_image = matches!(
        context.asset.kind,
        AssetKind::Image | AssetKind::GeneratedImage
    );

    let ext = values
        .get("target_ext")
        .map(String::as_str)
        .unwrap_or(if is_image { "webp" } else { "mp4" });
    let output = output_path(
        values,
        "output_path",
        default_output(&context.asset, "convert", ext),
    );

    let args = if is_image {
        // Image conversion: no audio/video codec flags, just input → output
        vec![
            "-i".to_string(),
            context.asset.path.to_string_lossy().to_string(),
            output.to_string_lossy().to_string(),
        ]
    } else {
        let video_codec = values
            .get("video_codec")
            .map(String::as_str)
            .unwrap_or("libx264");
        let audio_codec = values
            .get("audio_codec")
            .map(String::as_str)
            .unwrap_or("aac");
        vec![
            "-i".to_string(),
            context.asset.path.to_string_lossy().to_string(),
            "-c:v".to_string(),
            video_codec.to_string(),
            "-c:a".to_string(),
            audio_codec.to_string(),
            output.to_string_lossy().to_string(),
        ]
    };

    let video_codec = values.get("video_codec").map(String::as_str).unwrap_or("");
    let audio_codec = values.get("audio_codec").map(String::as_str).unwrap_or("");
    let reencode = if is_image {
        true
    } else {
        !(video_codec == "copy" && audio_codec == "copy")
    };

    Ok(standard_plan(
        context,
        args,
        vec![output],
        reencode,
        context.asset.probe.as_ref().and_then(|probe| {
            probe
                .primary_video_stream()
                .and_then(|stream| stream.width.zip(stream.height))
        }),
        Vec::new(),
    ))
}
