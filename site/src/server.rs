//! Site servi en local par Imbolo.

use anyhow::Result;
use askama::Template;
use imbolo_runtime::access::{Guard, Routes};
use imbolo_runtime::documentation::Documentation;
use imbolo_runtime::page::{ErrorView, Pages};
use imbolo_runtime::server::{self, App};

use crate::Site;
use crate::page::Missing;

/// Sert les pages jusqu'à l'arrêt demandé.
///
/// # Errors
///
/// Renvoie une erreur si l'adresse d'écoute n'est pas disponible.
pub async fn serve(site: Site) -> Result<()> {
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
    Missing::default()
        .render()
        .unwrap_or_else(|_| view.message.clone())
}
