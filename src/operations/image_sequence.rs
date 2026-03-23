use anyhow::{Result, bail};

use crate::{
    domain::operation::{
        FieldType, InputSupport, OperationCategory, OperationContext, OperationDefinition,
        OperationField, OperationValues, output_path, required,
    },
    operations::standard_plan,
};

const FIELDS: &[OperationField] = &[
    OperationField {
        key: "pattern",
        label: "Pattern",
        help: "Example: frame_%04d.png",
        field_type: FieldType::Text,
        default_value: "frame_%04d.png",
    },
    OperationField {
        key: "framerate",
        label: "Input framerate",
        help: "Sequence playback rate",
        field_type: FieldType::Text,
        default_value: "24",
    },
    OperationField {
        key: "output_path",
        label: "Output path",
        help: "Target video path",
        field_type: FieldType::Path,
        default_value: "sequence.mp4",
    },
];

pub fn definition() -> OperationDefinition {
    OperationDefinition {
        id: "image_sequence",
        label: "Build Video from Image Sequence",
        category: OperationCategory::Image,
        supported_inputs: &[InputSupport::Directory],
        fields: FIELDS,
        builder,
    }
}

fn builder(
    context: &OperationContext,
    values: &OperationValues,
) -> Result<crate::domain::job::CommandPlan> {
    if !context.asset.path.is_dir() {
        bail!("image sequence expects a directory input");
    }
    let pattern = required(values, "pattern")?;
    let framerate = values.get("framerate").map(String::as_str).unwrap_or("24");
    let output = output_path(values, "output_path", context.cwd.join("sequence.mp4"));
    let input_pattern = context.asset.path.join(pattern);
    let args = vec![
        "-framerate".to_string(),
        framerate.to_string(),
        "-i".to_string(),
        input_pattern.to_string_lossy().to_string(),
        "-c:v".to_string(),
        "libx264".to_string(),
        "-pix_fmt".to_string(),
        "yuv420p".to_string(),
        output.to_string_lossy().to_string(),
    ];
    Ok(standard_plan(
        context,
        args,
        vec![output],
        true,
        None,
        Vec::new(),
    ))
}
