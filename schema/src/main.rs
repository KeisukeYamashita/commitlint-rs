use clap::Parser;
use cli::config::Config;
use schemars::{Schema, generate::SchemaSettings};
use std::{
    fs::File,
    io::{self, BufWriter, Write},
};

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Path to save the JSON schema
    #[arg(long, short)]
    path: String,
}

fn config_schema() -> Schema {
    SchemaSettings::draft07()
        .into_generator()
        .into_root_schema_for::<Config>()
}

fn main() -> io::Result<()> {
    let mut output = BufWriter::new(File::create(Args::parse().path)?);
    serde_json::to_writer_pretty(&mut output, &config_schema())?;
    output.flush()
}

#[test]
fn draft_7_keeps_format_rules_as_nullable_strings() {
    let schema = serde_json::to_value(config_schema()).unwrap();
    assert_eq!(schema["$schema"], "http://json-schema.org/draft-07/schema#");
    for rule in ["TypeFormat", "ScopeFormat", "DescriptionFormat"] {
        let format = &schema["definitions"][rule]["properties"]["format"];
        assert_eq!(format["type"], serde_json::json!(["string", "null"]));
    }
}
