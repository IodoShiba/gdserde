
use godot::prelude::*;
use crate::location::GdSerdeLocation;

#[derive(GodotClass)]
#[class(init, base = RefCounted)]
pub struct GdToml {
    data_parsed : Variant,
    parse_error : i32,
    error_location : Option<GdSerdeLocation>
}


#[godot_api]
impl GdToml{

    /// Parse TOML text and store it in the object.
    /// returns OK if successful, otherwise ERR_PARSE_ERROR.
    #[func]
    pub fn parse(&mut self, text_toml : GString) -> godot::global::Error {
        let s = text_toml.to_string();
        let maybe_value = toml::from_str::<toml::Value>(&s);
        if let Err(err) = maybe_value {
            godot::global::printerr(&[err.to_string().to_godot().to_variant(); 1]);

            self.error_location = err.span().and_then(|span| GdSerdeLocation::from_offset(&s, span.start));

            self.parse_error = godot::global::Error::ERR_PARSE_ERROR.ord();
            return godot::global::Error::ERR_PARSE_ERROR;
        }

        let docs = maybe_value.expect("I thought maybe_value was Value, but actually was not.");
        let parsed = Self::toml_to_godot(docs);

        self.data_parsed = parsed;
        self.parse_error = godot::global::Error::OK.ord();
        self.error_location = None;
        godot::global::Error::OK
    }
    
    fn toml_to_godot(toml : toml::Value) -> godot::builtin::Variant {
        match toml {
            toml::Value::Table(map) => {
                godot::builtin::VarDictionary::from_iter(map.into_iter().map(|(k, v)| (k.to_variant(), Self::toml_to_godot(v)))).to_variant()
            },
            toml::Value::Array(seq) => {
                godot::builtin::Array::from_iter(
                    seq
                    .into_iter()
                    .map(|each| { Self::toml_to_godot(each) })
                ).to_variant()
            },
            toml::Value::Integer(ival) => {
                ival.to_variant()
            },
            toml::Value::Float(ival) => {
                ival.to_variant()
            }
            toml::Value::Boolean(bval) => {
                bval.to_variant()
            },
            toml::Value::String(strval) => {
                strval.to_variant()
            },
            toml::Value::Datetime(datetime) => {
                datetime.to_string().to_variant()
            }
        }
    }

    /// Convert the given Variant to TOML text.
    #[func]
    pub fn stringify(&mut self, var : Variant) -> GString {
        let val = Self::godot_to_toml(var);
        let yaml_text = toml::to_string(&val).unwrap_or_else(|err: toml::ser::Error| {panic!("{}", err)});
        let yaml_gtext = yaml_text.to_godot();
        yaml_gtext
    }

    fn godot_to_toml(var : Variant) -> toml::Value {
        if let Ok(array) = var.try_to::<VarArray>() {
            toml::Value::from(array.iter_shared().map(|v| {Self::godot_to_toml(v)}).collect::<Vec<toml::Value>>())
        } 
        else if let Ok(dic) = var.try_to::<VarDictionary>() {
            let mut mapping = toml::Table::new();
            dic.iter_shared()
                .map(|(k, v)| {(k.to_string(), Self::godot_to_toml(v))})
                .for_each(|(k, v)| {mapping.insert(k, v);});
            let map_const = mapping;
            toml::Value::Table(map_const)
        } 
        else if let Ok(int) = var.try_to::<i64>() {
            int.into()
        } else if let Ok(float) = var.try_to::<f64>() {
            float.into()
        } else if let Ok(bval) = var.try_to::<bool>() {
            bval.into()
        } else if let Ok(strval) = var.try_to::<String>() {
            strval.into()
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


impl Default for GdToml {
    fn default() -> Self {
        GdToml {
            data_parsed: Variant::default(),
            parse_error: godot::global::Error::ERR_INVALID_DATA.ord(),
            error_location: None
        }
    }
}

// Godot Engine外ではテストが実行できない

// #[cfg(test)]
// mod tests {
//     use godot::global::str_to_var;

//     use super::*;

//     #[test]
//     fn test_parse() {
//         let mut gd_toml = GdToml{data_parsed: Variant::default()};
//         let text_raw = r"
// title = 'TOML Example'
// [owner]
// name = 'Tom Preston-Werner'
// age = 30
// ";
//         let text = text_raw.to_godot();
//         let result = gd_toml.parse(text);
//         assert_eq!(result, godot::global::Error::OK);

//         let data = gd_toml.get_data();
//         let expected = str_to_var("{'title': 'TOML Example', 'owner': {'name': 'Tom Preston-Werner', 'age': 30}");
//         assert_eq!(expected.get_type(), godot::builtin::VariantType::DICTIONARY);
//         assert_eq!(data, expected);
//     }

// }
