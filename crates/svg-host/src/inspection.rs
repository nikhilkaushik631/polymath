//! Strict, bounded data crossing the child boundary; never a generic JSON widget.
use crate::protocol::{Result, io_error};
use serde::{
    Deserialize, Deserializer, Serialize,
    de::{self, MapAccess, Visitor},
};
use std::{collections::BTreeMap, fmt};

const MAX_ELEMENT_KINDS: usize = 128;
const MAX_ELEMENT_NAME_BYTES: usize = 64;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Inspection {
    pub source_bytes: usize,
    pub optimized_bytes: usize,
    pub original_elements: usize,
    pub optimized_elements: usize,
    #[serde(deserialize_with = "element_counts")]
    pub element_counts: BTreeMap<String, usize>,
    pub path_operations: usize,
    pub embedded_image_bytes: usize,
}
fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= MAX_ELEMENT_NAME_BYTES
        && name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-' | b'.'))
}
fn element_counts<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<BTreeMap<String, usize>, D::Error> {
    struct Counts;
    impl<'de> Visitor<'de> for Counts {
        type Value = BTreeMap<String, usize>;
        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a bounded map of unique SVG element names and positive counts")
        }
        fn visit_map<A: MapAccess<'de>>(
            self,
            mut map: A,
        ) -> std::result::Result<Self::Value, A::Error> {
            let mut values = BTreeMap::new();
            let mut total = 0usize;
            while let Some(name) = map.next_key::<String>()? {
                if values.len() >= MAX_ELEMENT_KINDS
                    || !valid_name(&name)
                    || values.contains_key(&name)
                {
                    return Err(de::Error::custom("invalid or duplicate SVG element name"));
                }
                let count = map.next_value::<usize>()?;
                total = total
                    .checked_add(count)
                    .ok_or_else(|| de::Error::custom("SVG element count overflow"))?;
                if count == 0 || total > svg_core::MAX_NODES {
                    return Err(de::Error::custom(
                        "SVG element counts exceed the bounded document",
                    ));
                }
                values.insert(name, count);
            }
            Ok(values)
        }
    }
    deserializer.deserialize_map(Counts)
}
impl Inspection {
    pub fn validate(&self) -> Result<()> {
        if self.source_bytes > svg_core::MAX_SOURCE_BYTES
            || self.optimized_bytes > svg_core::MAX_OUTPUT_BYTES
            || self.original_elements == 0
            || self.original_elements > svg_core::MAX_NODES
            || self.optimized_elements == 0
            || self.optimized_elements > self.original_elements
            || self.path_operations > svg_core::MAX_PATH_OPERATIONS
            || self.embedded_image_bytes > 768 * 1024
            || self.element_counts.len() > MAX_ELEMENT_KINDS
        {
            return Err(io_error());
        }
        let mut total = 0usize;
        for (name, count) in &self.element_counts {
            if !valid_name(name) || *count == 0 {
                return Err(io_error());
            }
            total = total.checked_add(*count).ok_or_else(io_error)?;
        }
        if total != self.optimized_elements {
            return Err(io_error());
        }
        Ok(())
    }
    /// Convert already validated wire metadata for the existing typed view.
    pub fn into_core(self) -> svg_core::Inspection {
        svg_core::Inspection {
            source_bytes: self.source_bytes,
            optimized_bytes: self.optimized_bytes,
            original_elements: self.original_elements,
            optimized_elements: self.optimized_elements,
            element_counts: self.element_counts,
            path_operations: self.path_operations,
            embedded_image_bytes: self.embedded_image_bytes,
        }
    }
}
impl TryFrom<&svg_core::Inspection> for Inspection {
    type Error = svg_core::Error;
    fn try_from(value: &svg_core::Inspection) -> Result<Self> {
        let result = Self {
            source_bytes: value.source_bytes,
            optimized_bytes: value.optimized_bytes,
            original_elements: value.original_elements,
            optimized_elements: value.optimized_elements,
            element_counts: value.element_counts.clone(),
            path_operations: value.path_operations,
            embedded_image_bytes: value.embedded_image_bytes,
        };
        result.validate()?;
        Ok(result)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn valid() -> Inspection {
        Inspection {
            source_bytes: 40,
            optimized_bytes: 40,
            original_elements: 2,
            optimized_elements: 2,
            element_counts: BTreeMap::from([("svg".into(), 1), ("rect".into(), 1)]),
            path_operations: 0,
            embedded_image_bytes: 0,
        }
    }
    #[test]
    fn inspection_rejects_duplicate_unknown_and_unbounded_fields() {
        let raw = serde_json::to_string(&valid()).unwrap();
        let duplicates = raw.replace("\"rect\":1", "\"rect\":1,\"rect\":1");
        assert!(serde_json::from_str::<Inspection>(&duplicates).is_err());
        let unknown = raw.replacen('{', "{\"nativePath\":\"/synthetic\",", 1);
        assert!(serde_json::from_str::<Inspection>(&unknown).is_err());
        let mut value = valid();
        value.element_counts.insert("x".repeat(65), 1);
        assert!(value.validate().is_err());
        let mut value = valid();
        value.original_elements = svg_core::MAX_NODES + 1;
        assert!(value.validate().is_err());
        let mut value = valid();
        value.element_counts.insert("svg".into(), 2);
        assert!(value.validate().is_err());
        let mut value = valid();
        value.path_operations = svg_core::MAX_PATH_OPERATIONS + 1;
        assert!(value.validate().is_err());
    }
    #[test]
    fn typed_inspection_preserves_complete_valid_counts() {
        let value = valid();
        value.validate().unwrap();
        let roundtrip: Inspection =
            serde_json::from_str(&serde_json::to_string(&value).unwrap()).unwrap();
        let core = roundtrip.into_core();
        assert_eq!(core.element_counts, value.element_counts);
        assert_eq!(core.optimized_elements, 2);
        assert!(Inspection::try_from(&core).is_ok());
    }
}
