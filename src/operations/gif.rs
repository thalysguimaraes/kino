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
        key: "start",
        label: "Start time",
        help: "Example: 00:00:03.0",
        field_type: FieldType::Text,
        default_value: "00:00:00.0",
    },
    OperationField {
        key: "duration",
        label: "Duration",
        help: "Example: 00:00:03.0",
        field_type: FieldType::Text,
        default_value: "00:00:03.0",
    },
    OperationField {
        key: "fps",
        label: "FPS",
        help: "Output fps",
        field_type: FieldType::Text,
        default_value: "10",
    },
    OperationField {
        key: "width",
        label: "Width",
        help: "Scale width",
        field_type: FieldType::Text,
        default_value: "480",
    },
    OperationField {
        key: "format",
        label: "Format",
        help: "gif or webp",
        field_type: FieldType::Choice(&["gif", "webp"]),
        default_value: "gif",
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
        id: "gif_webp",
        label: "Export GIF / WebP",
        category: OperationCategory::Video,
        supported_inputs: &[InputSupport::Video],
        fields: FIELDS,
        builder,
    }
}

fn builder(
    context: &OperationContext,
    values: &OperationValues,
) -> Result<crate::domain::job::CommandPlan> {
    let start = values
        .get("start")
        .map(String::as_str)
        .unwrap_or("00:00:00.0");
    let duration = values
        .get("duration")
        .map(String::as_str)
        .unwrap_or("00:00:03.0");
    let fps = values.get("fps").map(String::as_str).unwrap_or("10");
    let width = values.get("width").map(String::as_str).unwrap_or("480");
    let format = values.get("format").map(String::as_str).unwrap_or("gif");
    let output = output_path(
        values,
        "output_path",
        default_output(&context.asset, "preview", format),
    );
    let args = vec![
        "-ss".to_string(),
        start.to_string(),
        "-t".to_string(),
        duration.to_string(),
        "-i".to_string(),
        context.asset.path.to_string_lossy().to_string(),
        "-vf".to_string(),
        format!("fps={fps},scale={width}:-1:flags=lanczos"),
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
