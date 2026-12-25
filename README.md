<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/dravelimbolo/imbolo-docs/main/images/logo-nuit.svg">
    <img src="https://raw.githubusercontent.com/dravelimbolo/imbolo-docs/main/images/logo.svg" alt="Imbolo" width="276">
  </picture>
</p>

# Apprendre Rust et Imbolo

Cours en français pour apprendre le langage Rust, puis créer des applications web avec [Imbolo](https://github.com/dravelimbolo/imbolo). Les leçons partent de zéro, avec des images de la vie de tous les jours, des schémas et des exercices corrigés.

Le site : <https://dravelimbolo.github.io/imbolo-docs/>

## Faire les exercices

```bash
git clone https://github.com/dravelimbolo/imbolo-docs
cd imbolo-docs
cargo test -p variables
```

Chaque exercice est un dossier d'`exercices`. Le fichier à compléter est `src/enonce.rs`. Les tests échouent tant que la réponse manque : c'est normal.

## Voir le site sur sa machine

```bash
cargo run
```

Le site répond sur `http://127.0.0.1:3000`. Il est servi par Imbolo.

## Comment le site est publié

GitHub Pages n'héberge que des fichiers et ne fait pas tourner d'application. La même application Imbolo écrit donc toutes les pages à l'avance.

```mermaid
flowchart LR
    L["Leçons en Markdown"] --> S["Application Imbolo"]
    E["Exemples et exercices testés"] --> S
    S -- "cargo run" --> N["Site en local"]
    S -- "exporter" --> F["Fichiers"] --> G["GitHub Pages"]
```

| Dossier | Rôle |
|---|---|
| `contenu` | Leçons et programme |
| `exercices` | Code montré dans les leçons, énoncés, solutions et tests |
| `images`, `icones` | Dessins, lisibles en clair et en sombre |
| `styles`, `scripts` | Couleurs et mise en page, copie du code et recherche |
| `site` | Rendu des pages |
| `site.toml` | Adresse publique |

## Ce qui est vérifié

1. Chaque exemple est exécuté et son résultat comparé à celui de la leçon.
2. Chaque erreur montrée est bien celle du compilateur.
3. Chaque solution réussit les tests de son exercice.
4. Les leçons d'Imbolo sont jouées dans l'ordre sur un projet neuf : chaque commande, chaque fichier, chaque changement, jusqu'aux conteneurs de production.
5. Aucun lien interne ne mène dans le vide.

## Licence

Cours et code sous licence MIT. Voir [LICENSE](LICENSE). Les icônes viennent de [Lucide](https://lucide.dev), sous licence ISC : voir [leur licence](icones/LICENCE-LUCIDE.txt).
