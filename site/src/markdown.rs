//! Rendu d'une leçon en HTML.

use anyhow::{Result, bail};
use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd, html};

use crate::highlight;

pub struct Heading {
    pub id: String,
    pub title: String,
}

pub struct Rendered {
    pub html: String,
    /// Texte et code, pour la recherche.
    pub text: String,
    /// Titres de deuxième niveau, pour le sommaire.
    pub headings: Vec<Heading>,
}

pub fn render(text: &str) -> Result<Rendered> {
    let mut events = Vec::new();
    let mut headings: Vec<Heading> = Vec::new();
    let mut words = Vec::new();
    let mut parser = Parser::new_ext(text, Options::ENABLE_TABLES);
    while let Some(event) = parser.next() {
        match event {
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info))) => {
                let code = text_until(&mut parser, TagEnd::CodeBlock);
                words.push(code.clone());
                events.push(Event::Html(block(&info, &code)?.into()));
            }
            Event::Start(Tag::Heading { level, .. }) => {
                let title = typography(&text_until(&mut parser, TagEnd::Heading(level)));
                let id = slug(&title);
                words.push(title.clone());
                if headings.iter().any(|heading| heading.id == id) {
                    bail!("titre répété : {title}");
                }
                let shown = escape(&title);
                events.push(Event::Html(
                    format!("<{level} id=\"{id}\">{shown}</{level}>\n").into(),
                ));
                if level == pulldown_cmark::HeadingLevel::H2 {
                    headings.push(Heading { id, title });
                }
            }
            Event::Start(Tag::Table(_)) => {
                // Un tableau large défile seul, sans élargir la page.
                events.push(Event::Html("<div class=\"tableau\" tabindex=\"0\">".into()));
                events.push(event);
            }
            Event::End(TagEnd::Table) => {
                events.push(event);
                events.push(Event::Html("</div>\n".into()));
            }
            Event::Text(text) => {
                words.push(text.to_string());
                events.push(Event::Text(typography(&text).into()));
            }
            Event::Code(code) => {
                words.push(code.to_string());
                events.push(Event::Code(code));
            }
            event => events.push(event),
        }
    }
    let mut output = String::new();
    html::push_html(&mut output, events.into_iter());
    Ok(Rendered {
        html: output,
        text: words.join(" "),
        headings,
    })
}

fn text_until(parser: &mut Parser, end: TagEnd) -> String {
    let mut text = String::new();
    for event in parser.by_ref() {
        match event {
            Event::End(tag) if tag == end => break,
            Event::Text(part) | Event::Code(part) => text.push_str(&part),
            _ => {}
        }
    }
    text
}

fn block(info: &str, code: &str) -> Result<String> {
    let (language, role) = info.split_once(' ').unwrap_or((info, ""));
    if language == "schema" {
        return schema(code);
    }
    let shown = highlight::html(language, code);
    Ok(match (language, role) {
        ("bash", _) => format!(
            "<div class=\"bloc commande\" data-copie><pre tabindex=\"0\"><code>{shown}</code></pre></div>\n"
        ),
        ("text", _) => format!("<pre class=\"sortie\" tabindex=\"0\"><code>{shown}</code></pre>\n"),
        (_, "erreur") => format!(
            "<div class=\"bloc refuse\"><p class=\"note\">Ce code ne compile pas, c'est voulu.</p>\
             <pre tabindex=\"0\"><code>{shown}</code></pre></div>\n"
        ),
        _ => format!(
            "<div class=\"bloc\" data-copie><pre tabindex=\"0\"><code>{shown}</code></pre></div>\n"
        ),
    })
}

/// Schéma en étapes : une ligne `Nom : explication` par boîte, dans l'ordre de lecture.
fn schema(code: &str) -> Result<String> {
    let mut lines = code.lines();
    let caption = lines.next().unwrap_or_default();
    let mut boxes = String::new();
    for line in lines {
        let Some((name, detail)) = line.split_once(" : ") else {
            bail!("schéma, ligne sans « : » : {line}");
        };
        let (name, detail) = (escape(&typography(name)), escape(&typography(detail)));
        boxes.push_str(&format!(
            "<li><strong>{name}</strong><span>{detail}</span></li>"
        ));
    }
    let caption = escape(&typography(caption));
    Ok(format!(
        "<figure class=\"schema\"><ol role=\"list\">{boxes}</ol><figcaption>{caption}</figcaption></figure>\n"
    ))
}

/// Espaces insécables du français : un deux-points ne commence jamais une ligne.
pub fn typography(text: &str) -> String {
    let text = text.replace("« ", "«\u{a0}");
    [" :", " ;", " ?", " !", " »"]
        .iter()
        .fold(text, |text, mark| {
            text.replace(mark, &format!("\u{a0}{}", mark.trim_start()))
        })
}

pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Ancre lisible, sans accent.
pub fn slug(title: &str) -> String {
    let plain = without_accents(title);
    let words = plain.split(|character: char| !character.is_ascii_alphanumeric());
    let words: Vec<_> = words.filter(|word| !word.is_empty()).collect();
    words.join("-")
}

pub fn without_accents(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|character| match character {
            'à' | 'â' | 'ä' => 'a',
            'ç' => 'c',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            other => other,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn donne_une_ancre_a_chaque_titre() {
        let page = render("## L'été, déjà ?\n\ntexte\n\n### Détail").unwrap();
        assert!(page.html.contains("<h2 id=\"l-ete-deja\">"));
        assert_eq!(page.headings.len(), 1);
        assert!(render("## A\n\n## A").is_err());
    }

    #[test]
    fn garde_la_ponctuation_avec_son_mot() {
        let page = render("Il dit : « oui » ! `a : b`").unwrap();
        let expected = "Il dit\u{a0}: «\u{a0}oui\u{a0}»\u{a0}! <code>a : b</code>";
        assert!(page.html.contains(expected), "{}", page.html);
    }

    #[test]
    fn protege_le_texte_d_un_schema() {
        let page = render("```schema\nTitre\nA<b> : détail\n```").unwrap();
        assert!(page.html.contains("<strong>A&lt;b&gt;</strong>"));
        assert!(render("```schema\nTitre\nsans détail\n```").is_err());
    }
}
