use std::{collections::HashMap, error::Error, fs, path::Path};

use bluetext_driver_base::{Coordinate, LinkConfig, LinkMaterial};
use bluetext_driver_couchbase::bluetext::{Driver, FieldPath, Identifier, Keyspace, connect};

/// What `bundle.toml` declares.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Declared {
    collections: Vec<Collection>,
    indexes: Vec<Index>,
}

#[derive(serde::Deserialize)]
struct Collection {
    bucket: String,
    name: String,
}

#[derive(serde::Deserialize)]
struct Index {
    bucket: String,
    collection: String,
    name: String,
    fields: Vec<String>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // `b` passes: --phase <name> --projection <directory> --entries <file>
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flags: HashMap<_, _> = args
        .chunks_exact(2)
        .map(|pair| (&*pair[0], &pair[1]))
        .collect();
    let flag = |name: &str| flags.get(name).ok_or(format!("{name} is missing"));

    let declared: Declared = toml::from_str(&fs::read_to_string(flag("--entries")?)?)?;
    let couchbase = administrator(Path::new(flag("--projection")?)).await?;

    for Collection { bucket, name } in &declared.collections {
        couchbase
            .ensure_collection(None, bucket, None, name)
            .await?;
    }
    for index in &declared.indexes {
        let on = Keyspace::collection(
            Identifier::parse(&index.bucket)?,
            Identifier::parse(&index.collection)?,
        );
        let name = Identifier::parse(&index.name)?;
        let mut fields: Vec<FieldPath> = Vec::new();
        for field in &index.fields {
            fields.push(Identifier::parse(field)?.into());
        }
        couchbase.ensure_index(None, &on, &name, &fields).await?;
    }
    Ok(())
}

/// Couchbase, signed in as its administrator.
async fn administrator(projection: &Path) -> Result<Driver, Box<dyn Error>> {
    let read = |file: &str| fs::read_to_string(projection.join("links/management").join(file));
    let config = LinkConfig::__new(
        "management".into(),
        "couchbase".into(),
        "management".into(),
        Coordinate {
            protocol: read("protocol")?.trim().into(),
            host: read("host")?.trim().into(),
            port: read("port")?.trim().parse()?,
            base_path: "/".into(),
        },
        vec!["username".into(), "password".into()],
        LinkMaterial::Projection(projection.into()),
        Some("admin".into()),
    );
    Ok(connect(&config).await?)
}
