
use godot::prelude::*;
use crate::location::GdSerdeLocation;

#[derive(GodotClass)]
#[class(init, base = RefCounted)]
pub struct GdYaml {
    data_parsed : Variant,
    parse_error : i32,
    error_location: Option<GdSerdeLocation>
}

#[derive(GodotClass)]
#[class(init, base = RefCounted)]
struct TaggedValueGodot {
    /// The YAML tag, always prefixed with `!` (e.g. `&"!Foo"`).
    #[var(get = get_tag, set = set_tag)]
    tag : StringName,

    #[var]
    value : Variant
}

#[godot_api]
impl TaggedValueGodot {
    /// Create a tagged value that can be passed to GdYaml.stringify().
    /// `tag` may be given with or without the leading `!`.
    #[func]
    fn create(tag : StringName, value : Variant) -> Gd<Self> {
        Gd::from_object(TaggedValueGodot { tag: Self::normalize_tag(tag), value })
    }

    #[func]
    fn get_tag(&self) -> StringName {
        self.tag.clone()
    }

    /// Set the tag. A leading `!` is added if missing.
    #[func]
    fn set_tag(&mut self, tag : StringName) {
        self.tag = Self::normalize_tag(tag);
    }

    fn normalize_tag(tag : StringName) -> StringName {
        let s = tag.to_string();
        if s.is_empty() || s.starts_with('!') {
            tag
        } else {
            StringName::from(format!("!{}", s).as_str())
        }
    }
}

#[godot_api]
impl GdYaml{

    /// Parse YAML text and store it in the object.
    /// returns OK if successful, otherwise ERR_PARSE_ERROR.
    #[func]
    fn parse(&mut self, text_yaml : GString) -> godot::global::Error {
        let s = text_yaml.to_string();
        let maybe_value = serde_yaml::from_str::<serde_yaml::Value>(&s);
        if let Err(err) = maybe_value {
            godot::global::printerr(&[err.to_string().to_godot().to_variant(); 1]);
            self.parse_error = godot::global::Error::ERR_PARSE_ERROR.ord();

            let location: Option<crate::location::GdSerdeLocation> = err.location().map(|x| x.into());

            self.error_location = location;

            return godot::global::Error::ERR_PARSE_ERROR;
        }

        let docs = maybe_value.expect("I thought maybe_value was Value, but actually was not.");
        let parsed = Self::yaml_to_godot(docs);

        self.data_parsed = parsed;
        self.parse_error = godot::global::Error::OK.ord();
        self.error_location = None;
        godot::global::Error::OK
    }
    
    fn yaml_to_godot(yaml : serde_yaml::Value) -> godot::builtin::Variant {
        match yaml {
            serde_yaml::Value::Mapping(map) => {
                godot::builtin::VarDictionary::from_iter(map.into_iter().map(|(k, v)| (Self::yaml_to_godot(k), Self::yaml_to_godot(v)))).to_variant()
            },
            serde_yaml::Value::Sequence(seq) => {
                godot::builtin::Array::from_iter(
                    seq
                    .into_iter()
                    .map(|each| { Self::yaml_to_godot(each) })
                ).to_variant()
            },
            serde_yaml::Value::Number(n) => {
                if n.is_i64() {
                    n.as_i64().expect("I thought n was i64, but actually was not.").to_variant()
                } else if n.is_u64() {
                    let var_u64 = n.as_u64().expect("I thought n was u64, but actually was not.");
                    0_i64.saturating_add_unsigned(var_u64).to_variant()
                } else if n.is_f64() {
                    n.as_f64().expect("I thought n was f64, but actually was not.").to_variant()
                } else {
                    unreachable!()
                }
            },
            serde_yaml::Value::Bool(bval) => {
                bval.to_variant()
            },
            serde_yaml::Value::String(strval) => {
                strval.to_variant()
            },
            serde_yaml::Value::Tagged(tagged) => {
                let tag_string = tagged.tag.to_string();
                let tag = StringName::from(tag_string.as_str());
                Gd::from_object(
                    TaggedValueGodot{
                        tag,
                        value: Self::yaml_to_godot(tagged.value)
                    }).to_variant()
            },
            serde_yaml::Value::Null => {
                Variant::nil()
            }
        }
    }

    // Convert the given Variant to YAML text.
    #[func]
    fn stringify(&mut self, var : Variant) -> GString {
        let val = Self::godot_to_yaml(var);
        let yaml_text = serde_yaml::to_string(&val).unwrap_or_else(|err: serde_yaml::Error| {panic!("{}", err)});
        let yaml_gtext = yaml_text.to_godot();
        yaml_gtext
    }

    fn godot_to_yaml(var : Variant) -> serde_yaml::Value {
        if let Ok(array) = var.try_to::<VarArray>() {
            array.iter_shared().map(|each| {Self::godot_to_yaml(each)}).collect()
        } else if let Ok(dic) = var.try_to::<VarDictionary>() {
            let mut mapping = serde_yaml::Mapping::new();
            dic.iter_shared()
                .map(|(k, v)| {(Self::godot_to_yaml(k), Self::godot_to_yaml(v))})
                .for_each(|(k, v)| {mapping.insert(k, v);});
            let map_const = mapping;
            serde_yaml::Value::Mapping(map_const)
        } else if let Ok(int) = var.try_to::<i64>() {
            int.into()
        } else if let Ok(float) = var.try_to::<f64>() {
            float.into()
        } else if let Ok(bval) = var.try_to::<bool>() {
            bval.into()
        } else if let Ok(strval) = var.try_to::<String>() {
            strval.into()
        } else if let Ok(tagged) = var.try_to::<Gd<TaggedValueGodot>>() {
            let t = tagged.bind();
            let tag_string = t.tag.to_string();
            let value = Self::godot_to_yaml(t.value.clone());
            // Tag::new panics on an empty tag, so emit the bare value instead.
            if tag_string.trim_start_matches('!').is_empty() {
                value
            } else {
                serde_yaml::Value::Tagged(Box::new(serde_yaml::value::TaggedValue {
                    tag: serde_yaml::value::Tag::new(tag_string),
                    value,
                }))
            }
        } else {
            var.to_string().into()
        }
    }

    
    /// Get the parsed data.
    /// make sure to check parse error value before calling this function.
    /// see also get_parse_error().
    #[func]
    fn get_data(&self) -> Variant {
        return self.data_parsed.clone();
    }


    /// Get the error code of the last parse operation.
    #[func]
    fn get_parse_error(&self) -> godot::global::Error {
        return godot::global::Error::try_from_ord(self.parse_error).unwrap_or_else(|| panic!("Invalid error code: {}", self.parse_error));
    }

    /// Get the error location of the last parse operation.
    #[func]
    fn get_location(&self) -> Option<Gd<GdSerdeLocation>> {
        return self.error_location.clone().map(Gd::from_object)
    }
}


impl Default for GdYaml {
    fn default() -> Self {
        GdYaml {
            data_parsed: Variant::default(),
            parse_error: godot::global::Error::ERR_INVALID_DATA.ord(),
            error_location: None
        }
    }
}

impl From<serde_yaml::Location> for crate::location::GdSerdeLocation {
    fn from(value: serde_yaml::Location) -> Self {
        GdSerdeLocation::new(value.line() as i64, value.column() as i64)
    }
}


// Godot Engine外ではテストが実行できない

// #[cfg(test)]
// mod tests {
//     use godot::global::str_to_var;

//     use super::*;

//     #[test]
//     fn test_parse() {
//         let mut gd_toml = GdYaml{data_parsed: Variant::default()};
//         let text_raw = r"
// title: 'YAML Example'
// owner:
//   name: 'Tom Preston-Werner'
//   age: 30
// ";
//         let text = text_raw.to_godot();
//         let result = gd_toml.parse(text);
//         assert_eq!(result, godot::global::Error::OK);

//         let data = gd_toml.get_data();
//         let expected = str_to_var("{'title': 'YAML Example', 'owner': {'name': 'Tom Preston-Werner', 'age': 30}");
//         assert_eq!(expected.get_type(), godot::builtin::VariantType::DICTIONARY);
//         assert_eq!(data, expected);
//     }

// }
