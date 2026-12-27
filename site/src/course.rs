//! Parcours, étapes et leçons.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde::Deserialize;

use crate::Settings;
use crate::directive::Expander;
use crate::markdown::{self, Heading};

pub struct Course {
    pub slug: String,
    pub title: String,
    pub summary: String,
    /// Adresse du dessin qui l'illustre.
    pub image: String,
    pub stages: Vec<Stage>,
}

pub struct Stage {
    /// Ancre dans la page du parcours.
    pub id: String,
    pub title: String,
    pub steps: Vec<Step>,
}

/// Une leçon écrite, ou annoncée par son seul titre.
pub enum Step {
    Ready(Box<Lesson>),
    Coming(String),
}

pub struct Lesson {
    pub path: String,
    pub title: String,
    pub summary: String,
    pub minutes: u32,
    pub html: String,
    pub text: String,
    pub headings: Vec<Heading>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Program {
    parcours: Vec<RawCourse>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCourse {
    dossier: String,
    titre: String,
    resume: String,
    image: String,
    etapes: Vec<RawStage>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawStage {
    titre: String,
    lecons: Vec<RawStep>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum RawStep {
    Ready { page: String },
    Coming { titre: String },
}

/// En-tête d'une leçon, entre deux lignes `+++`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Header {
    titre: String,
    resume: String,
    minutes: u32,
}

impl Course {
    #[must_use]
    pub fn path(&self) -> String {
        format!("/{}/", self.slug)
    }

    pub fn lessons(&self) -> impl Iterator<Item = &Lesson> {
        self.staged_lessons().map(|(_, lesson)| lesson)
    }

    /// Leçons écrites, chacune avec son étape.
    pub fn staged_lessons(&self) -> impl Iterator<Item = (&Stage, &Lesson)> {
        self.stages.iter().flat_map(|stage| {
            stage.steps.iter().filter_map(move |step| match step {
                Step::Ready(lesson) => Some((stage, lesson.as_ref())),
                Step::Coming(_) => None,
            })
        })
    }

    /// Première leçon à ouvrir.
    #[must_use]
    pub fn start(&self) -> Option<&Lesson> {
        self.lessons().next()
    }
}

pub fn read(root: &Path, settings: &Settings) -> Result<Vec<Course>> {
    let text = fs::read_to_string(root.join("contenu/programme.toml"))?;
    let program: Program = toml::from_str(&text).context("contenu/programme.toml")?;
    let expander = Expander::new(root, settings);
    let courses = program.parcours.into_iter();
    courses.map(|raw| course(&expander, raw)).collect()
}

fn course(expander: &Expander, raw: RawCourse) -> Result<Course> {
    let stage = |stage: RawStage| -> Result<Stage> {
        let steps = stage.lecons.into_iter().map(|step| match step {
            RawStep::Coming { titre } => Ok(Step::Coming(markdown::typography(&titre))),
            RawStep::Ready { page } => {
                let lesson = lesson(expander, &raw.dossier, &page);
                let lesson = lesson.with_context(|| format!("{}/{page}.md", raw.dossier))?;
                Ok(Step::Ready(Box::new(lesson)))
            }
        });
        Ok(Stage {
            id: markdown::slug(&stage.titre),
            title: stage.titre,
            steps: steps.collect::<Result<_>>()?,
        })
    };
    let stages = raw.etapes.into_iter().map(stage).collect::<Result<_>>()?;
    Ok(Course {
        slug: raw.dossier,
        title: raw.titre,
        summary: markdown::typography(&raw.resume),
        image: format!("/images/{}.svg", raw.image),
        stages,
    })
}

/// Sépare l'en-tête TOML, entre deux lignes `+++`, du texte qui le suit.
pub fn split_header(text: &str) -> Result<(&str, &str)> {
    text.strip_prefix("+++\n")
        .and_then(|text| text.split_once("\n+++\n"))
        .context("en-tête absent")
}

fn lesson(expander: &Expander, course: &str, page: &str) -> Result<Lesson> {
    let text = expander.read(&format!("contenu/{course}/{page}.md"))?;
    let (header, body) = split_header(&text)?;
    let header: Header = toml::from_str(header)?;
    let rendered = markdown::render(&expander.expand(body)?)?;
    Ok(Lesson {
        path: format!("/{course}/{page}/"),
        title: markdown::typography(&header.titre),
        summary: markdown::typography(&header.resume),
        minutes: header.minutes,
        html: rendered.html,
        text: rendered.text,
        headings: rendered.headings,
    })
}
