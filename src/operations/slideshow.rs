use anyhow::{Result, bail};

use crate::{
    domain::operation::{
        FieldType, InputSupport, OperationCategory, OperationContext, OperationDefinition,
        OperationField, OperationValues, output_path,
    },
    operations::standard_plan,
};

const FIELDS: &[OperationField] = &[
    OperationField {
        key: "glob_pattern",
        label: "Glob pattern",
        help: "Example: *.png",
        field_type: FieldType::Text,
        default_value: "*.png",
    },
    OperationField {
        key: "seconds_per_image",
        label: "Seconds per image",
        help: "Each image display duration",
        field_type: FieldType::Text,
        default_value: "3",
    },
    OperationField {
        key: "output_path",
        label: "Output path",
        help: "Target video path",
        field_type: FieldType::Path,
        default_value: "slideshow.mp4",
    },
];

pub fn definition() -> OperationDefinition {
    OperationDefinition {
        id: "slideshow",
        label: "Build Slideshow Video",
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
        bail!("slideshow expects a directory input");
    }
    let pattern = values
        .get("glob_pattern")
        .map(String::as_str)
        .unwrap_or("*.png");
    let seconds = values
        .get("seconds_per_image")
        .map(String::as_str)
        .unwrap_or("3");
    let output = output_path(values, "output_path", context.cwd.join("slideshow.mp4"));
    let glob = context.asset.path.join(pattern);
    let args = vec![
        "-pattern_type".to_string(),
        "glob".to_string(),
        "-framerate".to_string(),
        format!("1/{seconds}"),
        "-i".to_string(),
        glob.to_string_lossy().to_string(),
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
