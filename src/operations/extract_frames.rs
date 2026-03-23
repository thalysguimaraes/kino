use anyhow::Result;

use crate::{
    domain::operation::{
        FieldType, InputSupport, OperationCategory, OperationContext, OperationDefinition,
        OperationField, OperationValues,
    },
    operations::standard_plan,
};

const INTERVAL_FIELDS: &[OperationField] = &[
    OperationField {
        key: "interval_seconds",
        label: "Interval seconds",
        help: "Extract one frame every N seconds",
        field_type: FieldType::Text,
        default_value: "10",
    },
    OperationField {
        key: "output_pattern",
        label: "Output pattern",
        help: "FFmpeg image sequence pattern",
        field_type: FieldType::Path,
        default_value: "",
    },
];

const FPS_FIELDS: &[OperationField] = &[
    OperationField {
        key: "fps",
        label: "Output fps",
        help: "Extract frames at a fixed fps",
        field_type: FieldType::Text,
        default_value: "1",
    },
    OperationField {
        key: "output_pattern",
        label: "Output pattern",
        help: "FFmpeg image sequence pattern",
        field_type: FieldType::Path,
        default_value: "",
    },
];

pub fn definitions() -> Vec<OperationDefinition> {
    vec![
        OperationDefinition {
            id: "extract_frames_interval",
            label: "Extract Frames Every N Seconds",
            category: OperationCategory::Extract,
            supported_inputs: &[InputSupport::Video],
            fields: INTERVAL_FIELDS,
            builder: interval_builder,
        },
        OperationDefinition {
            id: "extract_frames_fps",
            label: "Extract Frames at Fixed FPS",
            category: OperationCategory::Extract,
            supported_inputs: &[InputSupport::Video],
            fields: FPS_FIELDS,
            builder: fps_builder,
        },
    ]
}

fn interval_builder(
    context: &OperationContext,
    values: &OperationValues,
) -> Result<crate::domain::job::CommandPlan> {
    let interval = values
        .get("interval_seconds")
        .map(String::as_str)
        .unwrap_or("10");
    let pattern = values
        .get("output_pattern")
        .filter(|value| !value.trim().is_empty())
        .cloned()
        .unwrap_or_else(|| {
            context
                .asset
                .path
                .parent()
                .unwrap_or_else(|| std::path::Path::new("."))
                .join("frames_%04d.png")
                .to_string_lossy()
                .to_string()
        });
    let args = vec![
        "-i".to_string(),
        context.asset.path.to_string_lossy().to_string(),
        "-vf".to_string(),
        format!("fps=1/{interval}"),
        pattern.clone(),
    ];
    Ok(standard_plan(
        context,
        args,
        vec![std::path::PathBuf::from(pattern)],
        true,
        None,
        Vec::new(),
    ))
}

fn fps_builder(
    context: &OperationContext,
    values: &OperationValues,
) -> Result<crate::domain::job::CommandPlan> {
    let fps = values.get("fps").map(String::as_str).unwrap_or("1");
    let pattern = values
        .get("output_pattern")
        .filter(|value| !value.trim().is_empty())
        .cloned()
        .unwrap_or_else(|| {
            context
                .asset
                .path
                .parent()
                .unwrap_or_else(|| std::path::Path::new("."))
                .join("frames_%04d.png")
                .to_string_lossy()
                .to_string()
        });
    let args = vec![
        "-i".to_string(),
        context.asset.path.to_string_lossy().to_string(),
        "-vf".to_string(),
        format!("fps={fps}"),
        pattern.clone(),
    ];
    Ok(standard_plan(
        context,
        args,
        vec![std::path::PathBuf::from(pattern)],
        true,
        None,
        Vec::new(),
    ))
}
