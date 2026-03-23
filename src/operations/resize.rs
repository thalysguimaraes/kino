use anyhow::Result;

use crate::{
    domain::operation::{
        FieldType, InputSupport, OperationCategory, OperationContext, OperationDefinition,
        OperationField, OperationValues, bool_value, output_path, parse_dimensions,
    },
    operations::{default_output, standard_plan},
};

const FIELDS: &[OperationField] = &[
    OperationField {
        key: "dimensions",
        label: "Dimensions",
        help: "WIDTHxHEIGHT",
        field_type: FieldType::Text,
        default_value: "1280x720",
    },
    OperationField {
        key: "fit",
        label: "Keep aspect ratio",
        help: "true uses force_original_aspect_ratio=decrease",
        field_type: FieldType::Boolean,
        default_value: "true",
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
        id: "resize",
        label: "Resize",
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
    let (width, height) = parse_dimensions(
        values
            .get("dimensions")
            .map(String::as_str)
            .unwrap_or("1280x720"),
    )?;
    let fit = bool_value(values, "fit");
    let ext = values
        .get("output_ext")
        .map(String::as_str)
        .unwrap_or("mp4");
    let output = output_path(
        values,
        "output_path",
        default_output(&context.asset, "resize", ext),
    );
    let filter = if fit {
        format!("scale={width}:{height}:force_original_aspect_ratio=decrease")
    } else {
        format!("scale={width}:{height}")
    };
    let args = vec![
        "-i".to_string(),
        context.asset.path.to_string_lossy().to_string(),
        "-vf".to_string(),
        filter,
        output.to_string_lossy().to_string(),
    ];
    Ok(standard_plan(
        context,
        args,
        vec![output],
        true,
        Some((width, height)),
        Vec::new(),
    ))
}
