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
        key: "timestamp",
        label: "Timestamp",
        help: "Frame capture timestamp",
        field_type: FieldType::Text,
        default_value: "00:00:01.0",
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
        id: "thumbnail",
        label: "Poster Frame / Thumbnail",
        category: OperationCategory::Extract,
        supported_inputs: &[InputSupport::Video],
        fields: FIELDS,
        builder,
    }
}

fn builder(
    context: &OperationContext,
    values: &OperationValues,
) -> Result<crate::domain::job::CommandPlan> {
    let timestamp = values
        .get("timestamp")
        .map(String::as_str)
        .unwrap_or("00:00:01.0");
    let output = output_path(
        values,
        "output_path",
        default_output(&context.asset, "poster", "png"),
    );
    let args = vec![
        "-ss".to_string(),
        timestamp.to_string(),
        "-i".to_string(),
        context.asset.path.to_string_lossy().to_string(),
        "-frames:v".to_string(),
        "1".to_string(),
        output.to_string_lossy().to_string(),
    ];
    let estimated_dimensions = context.asset.probe.as_ref().and_then(|probe| {
        probe
            .primary_video_stream()
            .and_then(|stream| stream.width.zip(stream.height))
    });
    Ok(standard_plan(
        context,
        args,
        vec![output],
        true,
        estimated_dimensions,
        Vec::new(),
    ))
}
