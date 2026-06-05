//! Configuration options — mirrors [`javascript-obfuscator`'s option surface] 1:1.
//!
//! Field names use camelCase via `#[serde(rename_all = "camelCase")]` so JSON configs
//! authored against upstream's CLI/API drop in unchanged.
//!
//! Each transform in [`crate::transforms`] documents which options it consumes.
//! When adding a transform, add the option here AND wire defaults from upstream's
//! `DefaultPreset` so behavior matches.
//!
//! [`javascript-obfuscator`'s option surface]: https://github.com/javascript-obfuscator/javascript-obfuscator#javascript-obfuscator-options

use serde::{Deserialize, Serialize};

/// Target runtime for the obfuscated output. Mirrors upstream's `target`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum Target {
    #[default]
    Browser,
    BrowserNoEval,
    Node,
}

/// String-array encoding scheme. Mirrors upstream's `stringArrayEncoding` entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum StringArrayEncoding {
    None,
    Base64,
    Rc4,
}

/// Identifier name generator. Mirrors upstream's `identifierNamesGenerator`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum IdentifierNamesGenerator {
    #[default]
    HexadecimalNumber,
    HexadecimalNumericSeparator,
    Mangled,
    MangledShuffled,
    Dictionary,
}

/// Source-map mode. Mirrors upstream's `sourceMapMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum SourceMapMode {
    #[default]
    Separate,
    Inline,
}

/// Full option set. `#[non_exhaustive]` so adding fields is non-breaking.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
#[non_exhaustive]
pub struct ObfuscatorOptions {
    pub compact: bool,
    pub control_flow_flattening: bool,
    pub control_flow_flattening_threshold: f32,
    pub dead_code_injection: bool,
    pub dead_code_injection_threshold: f32,
    pub debug_protection: bool,
    pub debug_protection_interval: u32,
    pub disable_console_output: bool,
    pub domain_lock: Vec<String>,
    pub domain_lock_redirect_url: String,
    pub force_transform_strings: Vec<String>,
    pub identifier_names_cache: Option<serde_json::Value>,
    pub identifier_names_generator: IdentifierNamesGenerator,
    pub identifiers_dictionary: Vec<String>,
    pub identifiers_prefix: String,
    pub ignore_imports: bool,
    pub log: bool,
    pub numbers_to_expressions: bool,
    pub options_preset: Preset,
    pub rename_globals: bool,
    pub rename_properties: bool,
    pub rename_properties_mode: RenamePropertiesMode,
    pub reserved_names: Vec<String>,
    pub reserved_strings: Vec<String>,
    pub seed: i64,
    pub self_defending: bool,
    pub simplify: bool,
    pub source_map: bool,
    pub source_map_base_url: String,
    pub source_map_file_name: String,
    pub source_map_mode: SourceMapMode,
    pub source_map_sources_mode: SourceMapSourcesMode,
    pub split_strings: bool,
    pub split_strings_chunk_length: u32,
    pub string_array: bool,
    pub string_array_calls_transform: bool,
    pub string_array_calls_transform_threshold: f32,
    pub string_array_encoding: Vec<StringArrayEncoding>,
    pub string_array_indexes_type: Vec<StringArrayIndexesType>,
    pub string_array_index_shift: bool,
    pub string_array_rotate: bool,
    pub string_array_shuffle: bool,
    pub string_array_wrappers_count: u32,
    pub string_array_wrappers_chained_calls: bool,
    pub string_array_wrappers_parameters_max_count: u32,
    pub string_array_wrappers_type: StringArrayWrappersType,
    pub string_array_threshold: f32,
    pub target: Target,
    pub transform_object_keys: bool,
    pub unicode_escape_sequence: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum Preset {
    #[default]
    Default,
    LowObfuscation,
    MediumObfuscation,
    HighObfuscation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum RenamePropertiesMode {
    #[default]
    Safe,
    Unsafe,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum StringArrayIndexesType {
    HexadecimalNumber,
    HexadecimalNumericSeparator,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum StringArrayWrappersType {
    #[default]
    Variable,
    Function,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum SourceMapSourcesMode {
    #[default]
    SourcesContent,
    Sources,
}

impl Default for ObfuscatorOptions {
    /// Matches upstream's `DEFAULT_PRESET`.
    fn default() -> Self {
        Self {
            compact: true,
            control_flow_flattening: false,
            control_flow_flattening_threshold: 0.75,
            dead_code_injection: false,
            dead_code_injection_threshold: 0.4,
            debug_protection: false,
            debug_protection_interval: 0,
            disable_console_output: false,
            domain_lock: Vec::new(),
            domain_lock_redirect_url: "about:blank".to_owned(),
            force_transform_strings: Vec::new(),
            identifier_names_cache: None,
            identifier_names_generator: IdentifierNamesGenerator::default(),
            identifiers_dictionary: Vec::new(),
            identifiers_prefix: String::new(),
            ignore_imports: false,
            log: false,
            numbers_to_expressions: false,
            options_preset: Preset::default(),
            rename_globals: false,
            rename_properties: false,
            rename_properties_mode: RenamePropertiesMode::default(),
            reserved_names: Vec::new(),
            reserved_strings: Vec::new(),
            seed: 0,
            self_defending: false,
            simplify: true,
            source_map: false,
            source_map_base_url: String::new(),
            source_map_file_name: String::new(),
            source_map_mode: SourceMapMode::default(),
            source_map_sources_mode: SourceMapSourcesMode::default(),
            split_strings: false,
            split_strings_chunk_length: 10,
            string_array: true,
            string_array_calls_transform: true,
            string_array_calls_transform_threshold: 0.5,
            string_array_encoding: vec![StringArrayEncoding::None],
            string_array_indexes_type: vec![StringArrayIndexesType::HexadecimalNumber],
            string_array_index_shift: true,
            string_array_rotate: true,
            string_array_shuffle: true,
            string_array_wrappers_count: 1,
            string_array_wrappers_chained_calls: true,
            string_array_wrappers_parameters_max_count: 2,
            string_array_wrappers_type: StringArrayWrappersType::default(),
            string_array_threshold: 0.75,
            target: Target::default(),
            transform_object_keys: false,
            unicode_escape_sequence: false,
        }
    }
}

impl ObfuscatorOptions {
    /// Validate threshold ranges and other invariants. Called by the pipeline before transforms run.
    pub fn validate(&self) -> crate::Result<()> {
        let check = |name: &str, v: f32| -> crate::Result<()> {
            if !(0.0..=1.0).contains(&v) {
                return Err(crate::ObfuscationError::InvalidOption(format!(
                    "{name} must be in [0, 1], got {v}"
                )));
            }
            Ok(())
        };
        check("controlFlowFlatteningThreshold", self.control_flow_flattening_threshold)?;
        check("deadCodeInjectionThreshold", self.dead_code_injection_threshold)?;
        check("stringArrayThreshold", self.string_array_threshold)?;
        check("stringArrayCallsTransformThreshold", self.string_array_calls_transform_threshold)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_upstream_default_preset() {
        let o = ObfuscatorOptions::default();
        assert!(o.compact);
        assert!(o.simplify);
        assert!(o.string_array);
        assert!((o.string_array_threshold - 0.75).abs() < f32::EPSILON);
    }

    #[test]
    fn validate_catches_out_of_range_threshold() {
        let mut o = ObfuscatorOptions::default();
        o.string_array_threshold = 1.5;
        assert!(o.validate().is_err());
    }

    #[test]
    fn camel_case_json_roundtrip() {
        let o = ObfuscatorOptions::default();
        let j = serde_json::to_string(&o).expect("serialize");
        assert!(j.contains("\"stringArrayThreshold\""));
        assert!(j.contains("\"controlFlowFlattening\""));
        let back: ObfuscatorOptions = serde_json::from_str(&j).expect("deserialize");
        assert_eq!(back.string_array_threshold, o.string_array_threshold);
    }
}
