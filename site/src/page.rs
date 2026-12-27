//! Pages du site et fichiers qui les accompagnent.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::Result;
use askama::Template;

use crate::article::Article;
use crate::{Course, File, Lesson, Settings, Stage, Step};

const HTML: &str = "text/html; charset=utf-8";
/// Page servie par l'hébergeur pour une adresse inconnue.
pub const MISSING: &str = "/404.html";

/// Ce que chaque page a en commun.
struct Frame<'a> {
    settings: &'a Settings,
    courses: &'a [Course],
    path: &'a str,
}

impl<'a> Frame<'a> {
    fn new(settings: &'a Settings, courses: &'a [Course], path: &'a str) -> Self {
        Self {
            settings,
            courses,
            path,
        }
    }

    /// Valeur d'`aria-current` d'un lien du menu : cette page, ou la partie qui la contient.
    fn current(&self, path: &str) -> Option<&'static str> {
        if self.path == path {
            Some("page")
        } else if path != "/" && self.path.starts_with(path) {
            Some("true")
        } else {
            None
        }
    }
}

#[derive(Template)]
#[template(path = "accueil.html")]
struct Home<'a> {
    frame: Frame<'a>,
}

#[derive(Template)]
#[template(path = "parcours.html")]
struct CoursePage<'a> {
    frame: Frame<'a>,
    course: &'a Course,
}

#[derive(Template)]
#[template(path = "lecon.html")]
struct LessonPage<'a> {
    frame: Frame<'a>,
    course: &'a Course,
    stage: &'a Stage,
    lesson: &'a Lesson,
    previous: Option<&'a Lesson>,
    next: Option<&'a Lesson>,
}

#[derive(Template)]
#[template(path = "article.html")]
struct ArticlePage<'a> {
    frame: Frame<'a>,
    article: &'a Article,
}

#[derive(Template)]
#[template(path = "recherche.html")]
struct SearchPage<'a> {
    frame: Frame<'a>,
}

#[derive(Template)]
#[template(path = "404.html")]
struct Missing<'a> {
    frame: Frame<'a>,
}

pub fn render(settings: &Settings, courses: &[Course]) -> Result<BTreeMap<String, File>> {
    let mut files = BTreeMap::new();
    let mut add = |path: &str, content: String| {
        files.insert(
            path.to_owned(),
            File {
                kind: HTML,
                content,
            },
        );
    };
    add(
        "/",
        Home {
            frame: Frame::new(settings, courses, "/"),
        }
        .render()?,
    );
    let search = SearchPage {
        frame: Frame::new(settings, courses, "/recherche/"),
    };
    add("/recherche/", search.render()?);
    let missing = Missing {
        frame: Frame::new(settings, courses, MISSING),
    };
    add(MISSING, missing.render()?);
    for course in courses {
        let path = course.path();
        let page = CoursePage {
            frame: Frame::new(settings, courses, &path),
            course,
        };
        add(&path, page.render()?);
        let lessons: Vec<_> = course.staged_lessons().collect();
        for (index, (stage, lesson)) in lessons.iter().enumerate() {
            let page = LessonPage {
                frame: Frame::new(settings, courses, &lesson.path),
                course,
                stage,
                lesson,
                previous: index.checked_sub(1).map(|index| lessons[index].1),
                next: lessons.get(index + 1).map(|(_, lesson)| *lesson),
            };
            add(&lesson.path, page.render()?);
        }
    }
    Ok(files)
}

pub fn articles(
    settings: &Settings,
    courses: &[Course],
    articles: &[Article],
) -> Result<BTreeMap<String, File>> {
    let pages = articles.iter().map(|article| {
        let page = ArticlePage {
            frame: Frame::new(settings, courses, &article.path),
            article,
        };
        let file = File {
            kind: HTML,
            content: page.render()?,
        };
        Ok((article.path.clone(), file))
    });
    pages.collect()
}

/// Styles, scripts et dessins du dépôt.
pub fn assets(root: &Path) -> Result<BTreeMap<String, File>> {
    let mut files = BTreeMap::new();
    for (directory, extension, kind) in [
        ("styles", "css", "text/css; charset=utf-8"),
        ("scripts", "js", "text/javascript; charset=utf-8"),
        ("images", "svg", "image/svg+xml"),
        ("icones", "svg", "image/svg+xml"),
        ("icones", "txt", "text/plain; charset=utf-8"),
    ] {
        for entry in fs::read_dir(root.join(directory))? {
            let path = entry?.path();
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            if path.extension().is_some_and(|found| found == extension) {
                let content = fs::read_to_string(&path)?;
                files.insert(format!("/{directory}/{name}"), File { kind, content });
            }
        }
    }
    Ok(files)
}

pub fn sitemap(settings: &Settings, files: &BTreeMap<String, File>) -> File {
    let pages = files
        .iter()
        .filter(|(path, file)| file.kind == HTML && path.as_str() != MISSING);
    let addresses: String = pages
        .map(|(path, _)| format!("<url><loc>{}{path}</loc></url>", settings.adresse))
        .collect();
    File {
        kind: "application/xml",
        content: format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
             <urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">{addresses}</urlset>\n"
        ),
    }
}
