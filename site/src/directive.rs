//! Lignes `@…` d'une leçon : le code affiché vient toujours d'un fichier testé.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

use crate::Settings;

pub struct Expander {
    root: PathBuf,
    values: [(&'static str, String); 2],
}

impl Expander {
    pub fn new(root: &Path, settings: &Settings) -> Self {
        Self {
            root: root.to_owned(),
            values: [
                ("{{imbolo}}", settings.imbolo.clone()),
                ("{{revision}}", settings.revision.clone()),
            ],
        }
    }

    pub fn read(&self, path: &str) -> Result<String> {
        fs::read_to_string(self.root.join(path)).with_context(|| path.to_owned())
    }

    /// Remplace chaque directive par du Markdown.
    pub fn expand(&self, text: &str) -> Result<String> {
        let mut output = String::with_capacity(text.len());
        let (mut is_hidden, mut is_code) = (false, false);
        for line in text.lines() {
            // Contrôle joué par la CI, inutile à la lecture.
            is_hidden |= line.starts_with("<!-- verifier");
            if is_hidden {
                is_hidden = line != "-->";
                continue;
            }
            is_code ^= line.starts_with("```");
            // Dans un bloc de code, `@media` appartient au lecteur.
            match line.strip_prefix('@').filter(|_| !is_code) {
                Some(directive) => output.push_str(&self.directive(directive)?),
                None => output.push_str(line),
            }
            output.push('\n');
        }
        let fill = |text: String, (from, to): &(&str, String)| text.replace(from, to);
        Ok(self.values.iter().fold(output, fill))
    }

    fn directive(&self, line: &str) -> Result<String> {
        let (name, target) = line.split_once(' ').unwrap_or((line, ""));
        match name {
            "code" => self.example(target),
            "erreur" => {
                let code = self.read(&format!("exercices/{target}.rs"))?;
                Ok(format!("```rust erreur\n{code}```\n"))
            }
            "source" => {
                let code = self.read(&format!("exercices/{target}"))?;
                Ok(format!("```rust\n{code}```\n"))
            }
            "exercice" => self.exercise(target),
            "inclure" => {
                let text = self.read(&format!("contenu/commun/{target}.md"))?;
                self.expand(&text)
            }
            _ => bail!("directive inconnue : @{name}"),
        }
    }

    /// Exemple et ce qu'il affiche.
    fn example(&self, target: &str) -> Result<String> {
        let code = self.read(&format!("exercices/{target}.rs"))?;
        let shown = self.read(&format!("exercices/{target}.txt"))?;
        Ok(format!(
            "```rust\n{code}```\n\nCe programme affiche :\n\n```text\n{shown}```\n"
        ))
    }

    /// Énoncé, tests à réussir et solution repliée.
    fn exercise(&self, name: &str) -> Result<String> {
        let own = |file: &str| self.read(&format!("exercices/{name}/{file}"));
        let (statement, start) = (own("exercice.md")?, own("src/enonce.rs")?);
        let (tests, solution) = (own("tests/verifier.rs")?, own("src/solution.rs")?);
        let explanation = own("solution.md")?;
        Ok(format!(
            "<section class=\"exercice\">\n\n{statement}\n\
             Le fichier à compléter est `exercices/{name}/src/enonce.rs` :\n\n\
             ```rust\n{start}```\n\n\
             Vérifiez votre réponse :\n\n```bash\ncargo test -p {name}\n```\n\n\
             <details>\n<summary>Voir les tests</summary>\n\n```rust\n{tests}```\n\n</details>\n\n\
             <details>\n<summary>Voir la solution</summary>\n\n```rust\n{solution}```\n\n\
             {explanation}\n</details>\n\n</section>\n"
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn laisse_le_code_tel_quel() {
        let expander = Expander {
            root: PathBuf::new(),
            values: [
                ("{{imbolo}}", String::new()),
                ("{{revision}}", String::new()),
            ],
        };
        let code = "```css\n@media screen {}\n```\n";
        assert_eq!(expander.expand(code).unwrap(), code);
        assert!(expander.expand("@media screen {}").is_err());
    }
}
