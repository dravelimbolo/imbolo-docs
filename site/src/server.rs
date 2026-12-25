//! Site servi en local par Imbolo.

use std::sync::OnceLock;

use anyhow::Result;
use imbolo_runtime::access::{Guard, Routes};
use imbolo_runtime::documentation::Documentation;
use imbolo_runtime::page::{ErrorView, Pages};
use imbolo_runtime::server::{self, App};

use crate::Site;
use crate::page::MISSING;

/// Page montrée pour une adresse inconnue, la même que chez l'hébergeur.
static MISSING_PAGE: OnceLock<String> = OnceLock::new();

/// Sert les pages jusqu'à l'arrêt demandé.
///
/// # Errors
///
/// Renvoie une erreur si l'adresse d'écoute n'est pas disponible.
pub async fn serve(site: Site) -> Result<()> {
    if let Some(file) = site.files.get(MISSING) {
        MISSING_PAGE.get_or_init(|| file.content.clone());
    }
    let routes = site
        .files
        .into_iter()
        .fold(Routes::new(), |routes, (path, file)| {
            // Lu une fois et gardé jusqu'à l'arrêt : la mémoire n'a pas à être rendue avant.
            routes.asset(&path, file.kind, file.content.leak())
        });
    let documentation = Documentation::new(routes.document());
    let app = App {
        public: routes.into_router(Guard::closed()),
        relay: None,
        internal: None,
        background: Vec::new(),
        documentation,
        pages: Some(Pages {
            error,
            sign_in: None,
        }),
        languages: None,
    };
    Ok(server::serve(app).await?)
}

fn error(view: &ErrorView) -> String {
    MISSING_PAGE.get().unwrap_or(&view.message).clone()
}
