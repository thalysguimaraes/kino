use anyhow::Result;

use crate::{
    domain::operation::{
        FieldType, InputSupport, OperationCategory, OperationContext, OperationDefinition,
        OperationField, OperationValues, output_path,
    },
    operations::{default_output, standard_plan},
};

const EXTRACT_FIELDS: &[OperationField] = &[
    OperationField {
        key: "audio_ext",
        label: "Audio extension",
        help: "Example: mp3, wav, m4a",
        field_type: FieldType::Text,
        default_value: "mp3",
    },
    OperationField {
        key: "output_path",
        label: "Output path",
        help: "Leave blank to use a sibling file",
        field_type: FieldType::Path,
        default_value: "",
    },
];

const REMOVE_FIELDS: &[OperationField] = &[
    OperationField {
        key: "output_ext",
        label: "Output extension",
        help: "Example: mp4, mov, mkv",
        field_type: FieldType::Text,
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

pub fn definitions() -> Vec<OperationDefinition> {
    vec![
        OperationDefinition {
            id: "extract_audio",
            label: "Extract Audio",
            category: OperationCategory::Audio,
            supported_inputs: &[InputSupport::Video],
            fields: EXTRACT_FIELDS,
            builder: extract_builder,
        },
        OperationDefinition {
            id: "remove_audio",
            label: "Remove Audio",
            category: OperationCategory::Audio,
            supported_inputs: &[InputSupport::Video],
            fields: REMOVE_FIELDS,
            builder: remove_builder,
        },
    ]
}

fn extract_builder(
    context: &OperationContext,
    values: &OperationValues,
) -> Result<crate::domain::job::CommandPlan> {
    let ext = values.get("audio_ext").map(String::as_str).unwrap_or("mp3");
    let output = output_path(
        values,
        "output_path",
        default_output(&context.asset, "audio", ext),
    );
    let args = vec![
        "-i".to_string(),
        context.asset.path.to_string_lossy().to_string(),
        "-vn".to_string(),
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

fn remove_builder(
    context: &OperationContext,
    values: &OperationValues,
) -> Result<crate::domain::job::CommandPlan> {
    let ext = values
        .get("output_ext")
        .map(String::as_str)
        .unwrap_or("mp4");
    let output = output_path(
        values,
        "output_path",
        default_output(&context.asset, "silent", ext),
    );
    let args = vec![
        "-i".to_string(),
        context.asset.path.to_string_lossy().to_string(),
        "-an".to_string(),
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
