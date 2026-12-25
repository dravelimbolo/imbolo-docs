# Contribuer

## Branches

`main` est le site en ligne. `develop` sert à l'intégration. Aucun commit direct n'est accepté sur ces deux branches.

| Branche | Part de | Fusionne vers | Mode de fusion |
|---|---|---|---|
| `feature/<issue>-<nom>` | `develop` | `develop` | Rebase |
| `release/<date>` | `develop` | `main` puis `develop` | Commit de merge |

Une fusion dans `main` publie le site.

## Écrire une leçon

1. Créer une issue, puis une branche depuis `develop`.
2. Écrire `contenu/<parcours>/<leçon>.md`, avec un titre, un résumé et une durée entre deux lignes `+++`.
3. Dans `contenu/programme.toml`, remplacer `titre` par `page`.
4. Pour Rust, placer tout code montré dans `exercices/<leçon>`. Pour Imbolo, écrire des blocs que la CI joue.
5. Lancer les contrôles, puis ouvrir une PR liée à l'issue.

| Dans une leçon | Effet |
|---|---|
| `@code variables/examples/ticket` | Montre l'exemple et le résultat de `ticket.txt` |
| `@erreur variables/erreurs/E0384` | Montre un code refusé. Le nom du fichier est le code d'erreur |
| `@source tester-son-code/src/panier.rs` | Montre un fichier compilé et testé, sans résultat |
| `@exercice variables` | Montre l'énoncé, les tests et la solution repliée |
| `@inclure installer` | Reprend un texte de `contenu/commun` |
| Bloc `schema` | Un titre, puis une ligne `Nom : explication` par étape |
| Bloc `text dossier` | Contenu d'un dossier. Sans `dossier`, le bloc s'appelle « Résultat » |
| Citation qui commence par `**Dans la vie.**` | Encadré de la vie quotidienne |
| Bloc `bash execute` | Commande jouée par la CI, dans l'ordre |
| Bloc `bash serveur` | Commande qui lance l'application, relancée au besoin |
| Bloc `bash requete` | Commande jouée pendant que l'application tourne |
| Bloc `text attendu` | Lignes que la commande précédente doit afficher |
| Bloc `rust fichier modules/a/src/lib.rs` | Fichier entier, écrit par la CI |
| Bloc `text exemple deploiement/.env` | Contenu possible d'un fichier, seulement montré |
| Bloc `rust modifier modules/a/src/lib.rs` | Passage à changer : `+` ajoute, `-` retire, une espace garde |
| Bloc `bash production` | Commande jouée seulement si `PRODUCTION=oui`, comme dans la CI |
| Commentaire `<!-- verifier` | Contrôle joué comme `bash requete`, absent de la page. `<!-- verifier production` suit le bloc du même nom |

Les leçons d'un parcours continuent toutes le même projet, dans l'ordre du programme : `ma-boutique` pour `imbolo`, `bibliotheque` pour `notions`. Un nouveau parcours s'ajoute à `PROJETS` dans `scripts/verifier-commandes.py`.

## Ton

1. Une idée par phrase, un mot nouveau à la fois.
2. Chaque notion commence par une situation de la vie de tous les jours.
3. Montrer l'erreur que tout le monde fait, puis comment la lire.
4. Finir par un exercice et sa solution expliquée.
5. Écrire ses propres textes, sans reprendre ceux d'un autre cours.

Les textes utilisent des paragraphes, des tableaux et des listes numérotées.

## Contrôles locaux

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-features --locked
cargo deny --all-features check
scripts/verifier-commandes.py
scripts/verifier-commandes.py --parcours notions
```

Les deux derniers installent Imbolo et jouent toutes les leçons : ils demandent plusieurs minutes. Il leur faut Python 3.11, Node 22 et le port 3000 libre.

## Changer de version d'Imbolo

La révision enseignée est écrite une seule fois, dans `site/Cargo.toml`. La changer met à jour le site, la leçon d'installation et la vérification des commandes.

## Changer d'adresse

L'adresse publique est dans `site.toml`. Pour un nom de domaine :

1. Vérifier le domaine dans les réglages GitHub du compte, section Pages.
2. Créer les enregistrements DNS [indiqués par GitHub](https://docs.github.com/fr/pages/configuring-a-custom-domain-for-your-github-pages-site).
3. Saisir le domaine dans les réglages Pages du dépôt et activer HTTPS.
4. Changer `adresse` dans `site.toml` et publier.

## Commits

Les messages suivent Conventional Commits, par exemple `docs(rust): ajouter la leçon sur les fonctions`. Le code est en anglais, les textes et les commits sont en français.
