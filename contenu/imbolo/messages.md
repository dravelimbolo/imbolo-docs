+++
titre = "Envoyer des messages"
resume = "Écrire à une personne depuis l'application, sans la faire attendre et sans déranger personne pendant les essais."
minutes = 50
+++

## La boîte aux lettres

> **Dans la vie.** Vous glissez une lettre dans une boîte aux lettres et vous repartez. Vous n'attendez pas que le facteur arrive chez votre correspondante. Si la route est coupée, la poste essaie de nouveau demain.

Une application fait pareil : elle confie le message et répond tout de suite à la personne.

```bash execute
fw add mail
fw generate client
```

La seconde commande prévient le client React : la création d'un compte a changé, comme on va le voir.

En développement, aucun message ne part. Chacun est écrit dans un fichier du dossier `messages`. Vous pouvez tout essayer sans écrire à de vraies personnes.

## Ce que les comptes y gagnent

Le module `auth` change aussitôt : l'administrateur donne seulement une adresse, et un lien part. Le mot de passe se choisit après avoir ouvert ce lien. Deux avantages :

1. La personne est la seule à connaître son mot de passe.
2. Un mot de passe oublié se remplace.

```bash serveur
fw serve
```

Ouvrez `http://127.0.0.1:3000/administration/auth/comptes/ajouter` avec le compte administrateur, donnez une adresse inventée, puis lisez le fichier apparu dans `messages`.

<!-- verifier
curl -sf -b ../moi.txt http://127.0.0.1:3000/api/v1/auth/comptes -H 'Content-Type: application/json' -d '{"email":"lea@example.org"}'
sleep 2
grep -r 'lea@example.org' messages
-->

## Un module écrit à la main

Jusqu'ici, `fw` créait les modules. Écrivons-en un nous-mêmes : une page où l'on écrit à la boutique. Il n'a pas de base, il a juste besoin d'envoyer.

Un module est un dossier avec trois choses : sa fiche, son code et ses gabarits.

```toml fichier modules/courrier/Cargo.toml
[package]
name = "courrier"
version.workspace = true
edition.workspace = true
publish.workspace = true

[dependencies]
askama.workspace = true
axum.workspace = true
imbolo-mail.workspace = true
imbolo-runtime.workspace = true
serde.workspace = true

[lints]
workspace = true
```

```toml fichier modules/courrier/askama.toml
[general]
# Les gabarits communs viennent du dossier interface.
dirs = ["templates", "../../interface/templates"]
```

```rust fichier modules/courrier/src/lib.rs
//! Module courrier : écrire à la boutique.

use askama::Template;
use axum::extract::State;
use axum::response::{IntoResponse, Response};
use imbolo_mail::{Mailer, Message};
use imbolo_runtime::access::{Access, Routes};
use imbolo_runtime::input::{Form, FormState};
use imbolo_runtime::page::{Frame, Page, again};
use imbolo_runtime::{Error, Result};
use serde::Deserialize;

/// Adresse qui reçoit les messages de la boutique.
const BOUTIQUE: &str = "boutique@example.org";

/// Ce que le module fournit au câblage.
pub struct Module {
    pub routes: Routes,
}

/// Assemble le module.
#[must_use]
pub fn build(mailer: Mailer) -> Module {
    Module {
        routes: Routes::new()
            .page("/pages/ecrire", Access::Public, show)
            .action("/pages/ecrire", Access::Public, send)
            .with_state(mailer),
    }
}

#[derive(Deserialize)]
struct Lettre {
    adresse: String,
    texte: String,
}

#[derive(Template)]
#[template(path = "ecrire.html")]
struct EcrirePage {
    frame: Frame,
    form: FormState,
    is_sent: bool,
}

async fn show(frame: Frame) -> Page<EcrirePage> {
    Page(EcrirePage {
        frame,
        form: FormState::default(),
        is_sent: false,
    })
}

async fn send(
    State(mailer): State<Mailer>,
    frame: Frame,
    Form { state, content }: Form<Lettre>,
) -> Result<Response> {
    match content.and_then(check) {
        Ok(lettre) => {
            mailer.send_later(Message {
                to: BOUTIQUE.to_owned(),
                subject: "Un message de la boutique".to_owned(),
                text: format!("De : {}\n\n{}", lettre.adresse, lettre.texte),
            });
            let page = EcrirePage {
                frame,
                form: FormState::default(),
                is_sent: true,
            };
            Ok(Page(page).into_response())
        }
        Err(error) => again(state, error, |form| EcrirePage {
            frame,
            form,
            is_sent: false,
        }),
    }
}

fn check(lettre: Lettre) -> Result<Lettre> {
    let mut errors = Vec::new();
    if !lettre.adresse.contains('@') {
        errors.push(("adresse", "adresse électronique attendue".to_owned()));
    }
    if lettre.texte.trim().is_empty() {
        errors.push(("texte", "est obligatoire".to_owned()));
    }
    if errors.is_empty() {
        Ok(lettre)
    } else {
        Err(Error::invalid_fields(errors))
    }
}
```

### Lire ce fichier

Il paraît long, mais il a cinq parties, toujours les mêmes :

| Partie | Rôle |
|---|---|
| `struct Module` et `build` | La porte d'entrée : ce que le module demande et ce qu'il donne |
| `struct Lettre` | Ce que la personne envoie |
| `struct EcrirePage` | Ce que le gabarit affiche |
| `show` et `send` | Montrer la page, puis recevoir le formulaire |
| `check` | Les règles de la lettre |

Regardez de près `send` et `check` :

| Morceau | Ce qu'il fait |
|---|---|
| `content.and_then(check)` | Si la lecture a réussi, vérifie aussi les règles. Sinon, garde la première erreur |
| `mailer.send_later(…)` | Confie la lettre, sans attendre |
| `is_sent: true` | Le gabarit montrera « Votre message est parti » |
| `FormState::default()` | Un formulaire vide, car la lettre est partie |
| `again(state, error, …)` | Le même formulaire, avec ce que la personne a tapé et ses erreurs |
| `let mut errors = Vec::new()` | Une liste vide, qui peut grandir. On y met **toutes** les erreurs, pour ne pas les annoncer une par une |
| `texte.trim().is_empty()` | Une lettre faite d'espaces est une lettre vide |

```html fichier modules/courrier/templates/ecrire.html
{% extends "gabarits/page.html" %}
{% import "composants.html" as ui %}

{% block titre %}Nous écrire{% endblock %}

{% block contenu %}
<h1>Nous écrire</h1>
{% if is_sent %}
{% call ui::alerte("succes", "Votre message est parti.") %}{% endcall %}
{% endif %}
<form class="formulaire" method="post">
  {% call ui::champ(form, "adresse", "Votre adresse électronique", "email", remplissage="email") %}{% endcall %}
  {% call ui::champ(form, "texte", "Votre message") %}{% endcall %}
  {% call ui::bouton("Envoyer") %}{% endcall %}
</form>
{% endblock %}
```

| Morceau du gabarit | Ce qu'il fait |
|---|---|
| `{% if is_sent %}` | Montre le merci seulement après l'envoi |
| `<form … method="post">` | Envoie la lettre à la même adresse |
| `ui::champ(form, "adresse", …)` | Le nom `adresse` est celui du champ de `Lettre` |
| `remplissage="email"` | Le navigateur propose l'adresse de la personne |

Tout module a la même porte d'entrée : une fonction `build`. Ses paramètres disent ce dont il a besoin.

> **Dans la vie.** Un plombier arrive et dit : « il me faut l'arrivée d'eau ». Il ne la cherche pas dans vos murs. `build` demande un `Mailer`, et l'application le lui donne.

Il reste à présenter le module au projet, à deux endroits. `Cargo.toml` dit à Rust où il se trouve :

```toml modifier Cargo.toml
 [workspace.dependencies]
+courrier = { path = "modules/courrier" }
```

`fw.toml` dit à Imbolo qu'il fait partie de l'application :

```toml modifier fw.toml
+[modules.courrier]
+
 [modules.catalogue]
```

Demandez ensuite à `fw` de le brancher :

```bash execute
fw generate wiring
```

`http://127.0.0.1:3000/courrier/pages/ecrire` répond maintenant :

```bash requete
curl -sf http://127.0.0.1:3000/courrier/pages/ecrire \
  -d 'adresse=lea@example.org' -d 'texte=Avez-vous des lampes ?' | grep 'alerte-succes'
sleep 2
grep -r --no-filename 'lampes' messages
```

```text attendu
Avez-vous des lampes ?
```

## Attendre ou non ?

| Méthode | La personne | En cas de panne du serveur d'envoi |
|---|---|---|
| `send_later` | N'attend pas | Nouveaux essais, puis une ligne dans le journal |
| `send(…).await` | Attend la réponse | Reçoit l'erreur |

Dans la plupart des cas, `send_later` convient. Attention : un message qui attend dans la mémoire est perdu si l'application s'arrête. Pour un message qui ne doit jamais se perdre, la leçon sur les [tâches](/imbolo/taches-et-evenements/) montre comment le ranger dans la base.

## Pour de vrai

En production, trois réglages sont obligatoires :

| Réglage | Exemple |
|---|---|
| `FW_MAIL_URL` | `smtps://nom:secret@smtp.exemple.fr` |
| `FW_MAIL_FROM` | `Boutique <bonjour@exemple.fr>` |
| `FW_PUBLIC_URL` | `https://exemple.fr` |

S'il en manque un, l'application refuse de démarrer. C'est mieux que de découvrir un mois plus tard qu'aucun message n'est parti. `FW_MAIL_URL` contient un mot de passe : il ne va jamais dans Git.

## Exercice : répondre à la personne

La personne aimerait une confirmation. Envoyez-lui aussi un message, avec le texte « Nous avons bien reçu votre message. ».

<details>
<summary>Voir la solution</summary>

```rust modifier modules/courrier/src/lib.rs
                 text: format!("De : {}\n\n{}", lettre.adresse, lettre.texte),
             });
+            mailer.send_later(Message {
+                to: lettre.adresse,
+                subject: "Votre message".to_owned(),
+                text: "Nous avons bien reçu votre message.".to_owned(),
+            });
```

Un point à connaître : une personne peut écrire l'adresse d'une autre dans ce formulaire. Le texte de la réponse est donc fixe. Y recopier le message permettrait d'envoyer n'importe quoi à n'importe qui, en votre nom.

</details>

```bash execute
fw check --skip audit
git add --all
git commit --quiet --message "Ajouter le courrier"
```

## À retenir

1. En développement, les messages vont dans un dossier, pas chez les gens.
2. `send_later` ne fait pas attendre la personne.
3. Un module est un dossier avec une fonction `build`, déclaré dans `fw.toml`.
4. Ne recopiez jamais un texte inconnu dans un message envoyé à une adresse inconnue.
