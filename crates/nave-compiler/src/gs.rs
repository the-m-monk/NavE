use jsonc_parser::{JsonObject, JsonValue, parse_to_value};
use std::path::PathBuf;

pub struct GlobalState<'a> {
    pub config: JsonObject<'a>,
    pub working_directory: PathBuf,
    pub source_cache_dir: PathBuf,
}

fn val_to_pathbuf(config: &JsonObject, s: &str) -> PathBuf {
    let path_val = config
        .get_string(s)
        .unwrap_or_else(|| panic!("config lookup for '{s}' failed"));
    return PathBuf::from(path_val.as_ref());
}

impl<'a> GlobalState<'a> {
    pub fn new(config_text: &'a str) -> Result<Self, String> {
        let value =
            parse_to_value(config_text, &Default::default()).map_err(|error| error.to_string())?;

        match value {
            Some(JsonValue::Object(config)) => {
                let working_directory = val_to_pathbuf(&config, "working_directory");
                let source_cache_dir = val_to_pathbuf(&config, "source_cache_dir");

                Ok(Self {
                    config,
                    working_directory,
                    source_cache_dir,
                })
            }
            Some(_) => Err("config must be a JSON object".into()),
            None => Err("config is empty".into()),
        }
    }
}
