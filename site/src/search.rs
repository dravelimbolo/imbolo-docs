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
    sections: Vec<&'a str>,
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
            sections: lesson.headings.iter().map(|h| h.title.as_str()).collect(),
        })
        .collect();
    Ok(File {
        kind: "application/json",
        content: serde_json::to_string(&entries)?,
    })
}
