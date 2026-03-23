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
        help: "Example: 00:00:05.0",
        field_type: FieldType::Text,
        default_value: "00:00:05.0",
    },
    OperationField {
        key: "output_ext",
        label: "Output extension",
        help: "Output format",
        field_type: FieldType::Choice(&["mp4", "mkv", "mov", "webm", "wav"]),
        default_value: "mp4",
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
        id: "trim",
        label: "Trim",
        category: OperationCategory::Video,
        supported_inputs: &[InputSupport::Video, InputSupport::Audio],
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
        .unwrap_or("00:00:05.0");
    let ext = values
        .get("output_ext")
        .map(String::as_str)
        .unwrap_or("mp4");
    let output = output_path(
        values,
        "output_path",
        default_output(&context.asset, "trim", ext),
    );
    let args = vec![
        "-ss".to_string(),
        start.to_string(),
        "-i".to_string(),
        context.asset.path.to_string_lossy().to_string(),
        "-t".to_string(),
        duration.to_string(),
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
