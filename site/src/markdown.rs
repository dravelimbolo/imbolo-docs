//! Rendu d'une leçon en HTML.

use anyhow::{Result, bail};
use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd, html};

use crate::highlight;

/// Fin de la classe d'un bloc qui reçoit un bouton « Copier ».
const COPIED: &str = "\" data-copie";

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
    // Place du cadre d'un tableau, dont le nom vient de ses titres de colonnes.
    let mut table = None;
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
                table = Some((events.len(), words.len()));
                events.push(event);
            }
            Event::End(TagEnd::TableHead) => {
                if let Some((place, first)) = table.take() {
                    let frame = table_frame(&words[first..]);
                    events.insert(place, Event::Html(frame.into()));
                }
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
        html: dress(&output),
        text: words.join(" "),
        headings,
    })
}

/// Un tableau large défile seul, sans élargir la page.
fn table_frame(columns: &[String]) -> String {
    let name = escape(&typography(&columns.join(", ")));
    format!(
        "<div class=\"tableau\" role=\"region\" aria-label=\"Tableau : {name}\" tabindex=\"0\">"
    )
}

/// Ajoute les classes que Markdown ne sait pas écrire. Le code est protégé : il n'a pas de balise.
fn dress(html: &str) -> String {
    let html = html.replace("<th>", "<th scope=\"col\">").replace(
        "<blockquote>\n<p><strong>Dans la vie.</strong>",
        "<blockquote class=\"vie\">\n<p><strong>Dans la vie.</strong>",
    );
    let lines = html.lines().map(|line| {
        let drawing = line
            .strip_prefix("<p><img ")
            .and_then(|line| line.strip_suffix("</p>"));
        match drawing {
            Some(image) => format!("<figure class=\"dessin\"><img {image}</figure>\n"),
            None => format!("{line}\n"),
        }
    });
    lines.collect()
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
    let (role, path) = role.split_once(' ').unwrap_or((role, ""));
    let shown = match role {
        "modifier" => changes(language, code)?,
        _ => highlight::html(language, code.trim_end()),
    };
    let path = escape(path);
    let (class, title) = match (language, role) {
        (_, "fichier" | "exemple") => (COPIED, path.as_str()),
        (_, "modifier") => (" changement\"", path.as_str()),
        ("bash", _) => (COPIED, "Terminal"),
        ("text", "dossier") => (" sortie\"", "Dossier"),
        ("text", _) => (" sortie\"", "Résultat"),
        (_, "erreur") => (" refuse\"", "Ce code ne compile pas, c'est voulu."),
        ("rust", _) => (COPIED, "Rust"),
        ("html", _) => (COPIED, "HTML"),
        ("toml", _) => (COPIED, "TOML"),
        ("css", _) => (COPIED, "CSS"),
        ("tsx", _) => (COPIED, "React"),
        ("yaml", _) => (COPIED, "YAML"),
        ("json", _) => (" sortie\"", "Réponse"),
        _ => bail!("langage sans nom affiché : {language}"),
    };
    Ok(format!(
        "<figure class=\"bloc{class}><figcaption>{title}</figcaption>\
         <pre tabindex=\"0\" role=\"group\" aria-label=\"{title}\"><code>{shown}</code></pre></figure>\n"
    ))
}

/// Passage d'un fichier à changer : `+` ajoute une ligne, `-` la retire, une espace la garde.
fn changes(language: &str, code: &str) -> Result<String> {
    let mut output = String::new();
    for line in code.lines() {
        let mark = line.chars().next().unwrap_or(' ');
        let text = highlight::html(language, line.get(1..).unwrap_or_default());
        match mark {
            '+' => output.push_str(&format!("<ins>{text}</ins>\n")),
            '-' => output.push_str(&format!("<del>{text}</del>\n")),
            ' ' => output.push_str(&format!("<span>{text}</span>\n")),
            _ => bail!("changement, ligne sans signe : {line}"),
        }
    }
    Ok(output.trim_end().to_owned())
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
        "<figure class=\"schema\"><figcaption>{caption}</figcaption><ol role=\"list\">{boxes}</ol></figure>\n"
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
    fn nomme_les_tableaux_les_dessins_et_les_images_de_la_vie() {
        let page = render("| `a` | B |\n|---|---|\n| c | d |").unwrap().html;
        assert!(page.contains("aria-label=\"Tableau : a, B\""), "{page}");
        assert!(page.contains("<th scope=\"col\">B</th>"), "{page}");
        let page = render("![Un bocal](/a.svg)\n\n> **Dans la vie.** Oui.\n\n> Note.").unwrap();
        assert!(
            page.html
                .contains("<figure class=\"dessin\"><img src=\"/a.svg\"")
        );
        assert_eq!(page.html.matches("class=\"vie\"").count(), 1);
        assert_eq!(page.html.matches("<blockquote>").count(), 1);
    }

    #[test]
    fn ne_touche_pas_au_code_montre() {
        let page = render("```html\n<p><img src=\"a\"></p>\n<th>\n```").unwrap();
        assert!(page.html.contains("&lt;p&gt;&lt;img"));
        assert!(page.html.contains("&lt;th&gt;</code>"));
        assert!(render("```cobol\nx\n```").is_err());
    }

    #[test]
    fn montre_les_lignes_a_changer() {
        let page =
            render("```rust modifier app/src/a.rs\n fn a() {\n-    b\n+    \"<c>\"\n }\n```");
        let page = page.unwrap().html;
        assert!(page.contains("<figcaption>app/src/a.rs</figcaption>"));
        assert!(page.contains("<del>    b</del>"), "{page}");
        assert!(page.contains("&lt;c&gt;&quot;</span></ins>"), "{page}");
        assert!(render("```rust modifier a\nx\n```").is_err());
    }

    #[test]
    fn protege_le_texte_d_un_schema() {
        let page = render("```schema\nTitre\nA<b> : détail\n```").unwrap();
        assert!(page.html.contains("<strong>A&lt;b&gt;</strong>"));
        assert!(render("```schema\nTitre\nsans détail\n```").is_err());
    }
}
