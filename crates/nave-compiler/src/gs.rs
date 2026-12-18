use jsonc_parser::{JsonObject, JsonValue, parse_to_value};
use std::path::PathBuf;

pub struct GlobalState<'a> {
    pub config: JsonObject<'a>,
    pub working_directory: PathBuf,
}

impl<'a> GlobalState<'a> {
    pub fn new(config_text: &'a str) -> Result<Self, String> {
        let value =
            parse_to_value(config_text, &Default::default()).map_err(|error| error.to_string())?;

        match value {
            Some(JsonValue::Object(config)) => {
                let working_directory = config
                    .get_string("working_directory")
                    .ok_or("working_directory must be a string")?;
                let working_directory = PathBuf::from(working_directory.as_ref());

                Ok(Self {
                    config,
                    working_directory,
                })
            }
            Some(_) => Err("config must be a JSON object".into()),
            None => Err("config is empty".into()),
        }
    }
}
