use anyhow::{Result, bail};

use crate::{
    domain::{
        asset::AssetKind,
        operation::{
            FieldType, InputSupport, OperationCategory, OperationContext, OperationDefinition,
            OperationField, OperationValues, output_path,
        },
    },
    operations::{default_output, standard_plan},
};

const FIELDS: &[OperationField] = &[
    OperationField {
        key: "container",
        label: "Target container",
        help: "Container format",
        field_type: FieldType::Choice(&["mkv", "mp4", "mov", "webm", "avi"]),
        default_value: "mkv",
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
        id: "remux",
        label: "Remux",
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
    if context.asset.kind != AssetKind::Video {
        bail!("remux only supports video inputs");
    }
    let container = values.get("container").map(String::as_str).unwrap_or("mkv");
    let output = output_path(
        values,
        "output_path",
        default_output(&context.asset, "remux", container),
    );
    let args = vec![
        "-i".to_string(),
        context.asset.path.to_string_lossy().to_string(),
        "-c".to_string(),
        "copy".to_string(),
        output.to_string_lossy().to_string(),
    ];
    Ok(standard_plan(
        context,
        args,
        vec![output],
        false,
        None,
        Vec::new(),
    ))
}
