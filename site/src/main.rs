//! Site de documentation d'Imbolo.
//!
//! La même application Imbolo sert les pages en local et les écrit pour l'hébergement.

use std::path::Path;

use anyhow::{Result, bail};
use site::{build, export, server};

#[tokio::main]
async fn main() -> Result<()> {
    let root = site::root();
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    let words: Vec<_> = arguments.iter().map(String::as_str).collect();
    match words.as_slice() {
        [] | ["servir"] => server::serve(build(&root)?).await,
        ["exporter", directory] => {
            let site = build(&root)?;
            let count = export::write(&site, Path::new(directory))?;
            println!("{count} fichiers écrits dans {directory}");
            Ok(())
        }
        _ => bail!("usage : site [servir | exporter <dossier>]"),
    }
}
