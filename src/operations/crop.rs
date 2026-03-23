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
        key: "width",
        label: "Crop width",
        help: "Output crop width",
        field_type: FieldType::Text,
        default_value: "1080",
    },
    OperationField {
        key: "height",
        label: "Crop height",
        help: "Output crop height",
        field_type: FieldType::Text,
        default_value: "1080",
    },
    OperationField {
        key: "x",
        label: "Crop X",
        help: "Left offset",
        field_type: FieldType::Text,
        default_value: "0",
    },
    OperationField {
        key: "y",
        label: "Crop Y",
        help: "Top offset",
        field_type: FieldType::Text,
        default_value: "0",
    },
    OperationField {
        key: "output_ext",
        label: "Output extension",
        help: "Output format",
        field_type: FieldType::Choice(&["png", "jpg", "webp", "mp4", "mkv", "mov"]),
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
        id: "crop",
        label: "Crop",
        category: OperationCategory::Image,
        supported_inputs: &[InputSupport::Video, InputSupport::Image],
        fields: FIELDS,
        builder,
    }
}

fn builder(
    context: &OperationContext,
    values: &OperationValues,
) -> Result<crate::domain::job::CommandPlan> {
    let width = values.get("width").map(String::as_str).unwrap_or("1080");
    let height = values.get("height").map(String::as_str).unwrap_or("1080");
    let x = values.get("x").map(String::as_str).unwrap_or("0");
    let y = values.get("y").map(String::as_str).unwrap_or("0");
    let ext = values
        .get("output_ext")
        .map(String::as_str)
        .unwrap_or("mp4");
    let output = output_path(
        values,
        "output_path",
        default_output(&context.asset, "crop", ext),
    );
    let args = vec![
        "-i".to_string(),
        context.asset.path.to_string_lossy().to_string(),
        "-vf".to_string(),
        format!("crop={width}:{height}:{x}:{y}"),
        output.to_string_lossy().to_string(),
    ];
    let estimated_dimensions = Some((width.parse().unwrap_or(0), height.parse().unwrap_or(0)));
    Ok(standard_plan(
        context,
        args,
        vec![output],
        true,
        estimated_dimensions,
        Vec::new(),
    ))
}
