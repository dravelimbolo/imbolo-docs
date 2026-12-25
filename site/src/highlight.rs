//! Couleurs du code Rust, par classes : la politique de sécurité interdit les styles en ligne.

use crate::markdown::escape;

const KEYWORDS: [&str; 38] = [
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type",
    "unsafe", "use", "where", "while",
];

/// Types fournis par le langage.
const TYPES: [&str; 17] = [
    "bool", "char", "f32", "f64", "i8", "i16", "i32", "i64", "i128", "isize", "str", "u8", "u16",
    "u32", "u64", "u128", "usize",
];

pub fn html(language: &str, code: &str) -> String {
    if language != "rust" {
        return escape(code);
    }
    let mut output = String::new();
    let mut rest = code;
    let mut is_named = false;
    while !rest.is_empty() {
        let (length, mut class) = token(rest);
        // Le nom qui suit `fn` est celui d'une fonction.
        if is_named && class.is_none() && !rest.starts_with(' ') {
            class = Some("fonction");
        }
        if !rest.starts_with(' ') {
            is_named = &rest[..length] == "fn";
        }
        let (text, next) = rest.split_at(length);
        let text = escape(text);
        match class {
            Some(class) => output.push_str(&format!("<span class=\"c-{class}\">{text}</span>")),
            None => output.push_str(&text),
        }
        rest = next;
    }
    output
}

/// Longueur du premier élément et sa classe.
fn token(code: &str) -> (usize, Option<&'static str>) {
    let first = code.chars().next().unwrap_or_default();
    if code.starts_with("//") {
        return (code.find('\n').unwrap_or(code.len()), Some("remarque"));
    }
    if code.starts_with("#[") {
        let end = code.find(']').map_or(code.len(), |end| end + 1);
        return (end, Some("remarque"));
    }
    if first == '"' {
        return (quoted(code), Some("chaine"));
    }
    if first == '\'' {
        // `'a'` est un caractère, `'a` une durée de vie.
        let end = quoted(code);
        let is_character = code[..end].chars().filter(|c| *c != '\\').count() == 3;
        return if is_character {
            (end, Some("chaine"))
        } else {
            (1, None)
        };
    }
    let word = |code: &str| {
        let is_part = |c: char| c.is_alphanumeric() || c == '_';
        code.find(|c| !is_part(c)).unwrap_or(code.len())
    };
    if first.is_ascii_digit() {
        return (word(code), Some("nombre"));
    }
    if first.is_alphabetic() || first == '_' {
        let end = word(code);
        let (name, next) = code.split_at(end);
        if next.starts_with('!') && !next.starts_with("!=") {
            return (end + 1, Some("fonction"));
        }
        let is_known = KEYWORDS.contains(&name) || TYPES.contains(&name);
        return (end, is_known.then_some("mot"));
    }
    (first.len_utf8(), None)
}

/// Fin d'un texte entre guillemets, sans s'arrêter sur un guillemet échappé.
fn quoted(code: &str) -> usize {
    let mut characters = code.char_indices();
    let quote = characters.next().map(|(_, quote)| quote);
    while let Some((index, character)) = characters.next() {
        if character == '\\' {
            characters.next();
        } else if Some(character) == quote {
            return index + character.len_utf8();
        }
    }
    code.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colore_sans_changer_le_texte() {
        let code = "#[test]\nlet é: u32 = \"a \\\" <b>\"; // fin\nfn f<'a>(c: char) { 'x'; '\\n'; 12; a!(b != c) }";
        let shown = html("rust", code);
        let mut plain = String::new();
        for part in shown.split('<') {
            plain.push_str(part.split_once('>').map_or(part, |(_, text)| text));
        }
        assert_eq!(plain, escape(code));
        for expected in [
            "<span class=\"c-mot\">let</span>",
            "<span class=\"c-chaine\">&quot;a \\&quot; &lt;b&gt;&quot;</span>",
            "<span class=\"c-remarque\">// fin</span>",
            "&lt;'a&gt;",
            "<span class=\"c-chaine\">'\\n'</span>",
            "<span class=\"c-nombre\">12</span>",
            "<span class=\"c-remarque\">#[test]</span>",
            "<span class=\"c-mot\">u32</span>",
            "<span class=\"c-mot\">fn</span> <span class=\"c-fonction\">f</span>&lt;",
            "<span class=\"c-fonction\">a!</span>(b != c)",
        ] {
            assert!(shown.contains(expected), "{expected} absent de {shown}");
        }
        assert_eq!(html("toml", "let <a>"), "let &lt;a&gt;");
    }
}
