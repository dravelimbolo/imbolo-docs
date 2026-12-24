//! Index de recherche, lu par le navigateur.

use anyhow::Result;
use serde::Serialize;

use crate::{Course, File};

#[derive(Serialize)]
struct Entry<'a> {
    chemin: &'a str,
    parcours: &'a str,
    titre: &'a str,
    resume: &'a str,
    texte: &'a str,
}

pub fn index(courses: &[Course]) -> Result<File> {
    let entries: Vec<_> = courses
        .iter()
        .flat_map(|course| course.lessons().map(move |lesson| (course, lesson)))
        .map(|(course, lesson)| Entry {
            chemin: &lesson.path,
            parcours: &course.title,
            titre: &lesson.title,
            resume: &lesson.summary,
            texte: &lesson.text,
        })
        .collect();
    Ok(File {
        kind: "application/json",
        content: serde_json::to_string(&entries)?,
    })
}
