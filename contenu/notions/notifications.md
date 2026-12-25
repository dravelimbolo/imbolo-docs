+++
titre = "Les notifications"
resume = "Prévenir une personne dans sa page ouverte, et demander un service à un autre module par son contrat."
minutes = 30
+++

## La ligne qui reste ouverte

> **Dans la vie.** Vous attendez au guichet. Demander chaque minute « c'est prêt ? » fatigue tout le monde. On vous donne un petit boîtier : il vibrera au bon moment.

Un navigateur pose une question, l'application répond, puis ils raccrochent. Un **WebSocket** est une ligne qui reste ouverte. L'application peut alors parler la première.

```schema
Une notification
Ouvrir : le navigateur ouvre la ligne, avec la session de la personne
Demander : un module dit « préviens-la »
Parler : le module notifications trouve sa ligne
Montrer : le message s'affiche, sans recharger la page
```

| Moyen | Arrive | Si la personne est absente |
|---|---|---|
| Notification | Tout de suite | Perdu |
| [Message](/notions/messages/) | Bientôt | L'attend dans sa boîte |
| Donnée enregistrée | À la prochaine visite | L'attend dans l'application |

Une notification est un petit plus. L'information importante existe toujours ailleurs.

## L'ajouter

```bash execute
fw add websocket
```

| Adresse | Accès | Rôle |
|---|---|---|
| `/notifications/flux` | Personne connectée | La ligne ouverte |
| `POST /api/v1/notifications` | `admin` | Prévenir une personne avec `recipient`, ou tout le monde |

Dans les pages du serveur, l'affichage est déjà fait. Dans un client séparé, il reste à écrire.

## Demander à un autre module

La bibliothèque veut un bouton « la séance va commencer ». C'est `agenda` qui connaît les séances, et `notifications` qui sait parler aux navigateurs. L'un va demander à l'autre, par son **contrat** :

```rust
#[async_trait]
pub trait Notifications: Send + Sync {
    async fn notify(&self, recipient: Option<i64>, message: String) -> Result<()>;
}
```

Appeler un contrat demande toujours les mêmes gestes. Apprenez-les une fois, ils servent partout.

**1. Le déclarer.** Sans cette ligne, `fw check` refuse l'appel :

```toml modifier fw.toml
 [modules.agenda]
 database = "sqlite"
+depend_de = ["notifications"]
```

```toml modifier modules/agenda/Cargo.toml
 imbolo-runtime.workspace = true
+notifications-contract.workspace = true
 serde.workspace = true
```

**2. L'employer** dans un cas d'usage :

```rust fichier modules/agenda/src/application/rappel.rs
//! Rappeler une séance aux personnes connectées.

use std::sync::Arc;

use imbolo_runtime::Result;
use notifications_contract::Notifications;

use super::seance::SeanceService;

pub struct Rappels {
    pub seances: Arc<SeanceService>,
    pub notifications: Arc<dyn Notifications>,
}

impl Rappels {
    pub async fn envoyer(&self, seance: i64) -> Result<()> {
        let seance = self.seances.find(seance).await?;
        let texte = format!("« {} » va commencer.", seance.content.titre);
        self.notifications.notify(None, texte).await
    }
}
```

### Lire ce cas d'usage

| Morceau | Ce qu'il fait |
|---|---|
| `struct Rappels` | Un petit service, avec ce dont il a besoin pour travailler |
| `Arc<SeanceService>` | Le service des séances, **partagé** : `Arc` permet à plusieurs parties du code de tenir le même objet |
| `Arc<dyn Notifications>` | « N'importe qui, pourvu qu'il tienne la promesse `Notifications` » |
| `.find(seance).await?` | Cherche la séance. `await` attend, `?` arrête tout si elle n'existe pas, et la réponse devient 404 |
| `format!("« {} »…")` | Écrit la phrase avec le titre de la séance |
| `.notify(None, texte)` | Demande au module voisin de parler |

`Rappels` ne sait pas qu'il existe des WebSockets. Il connaît une phrase à dire et quelqu'un à qui la confier. Dans un test, on lui donne un faux voisin qui note ce qu'il entend.

`None` parle à tout le monde. `Some(personne.id)` parle à une seule personne, sur tous ses onglets.

**3. Lui donner une adresse :**

```rust fichier modules/agenda/src/adapters/http/rappel.rs
//! URL des rappels.

use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use imbolo_runtime::Result;
use imbolo_runtime::access::{Access, Routes};
use imbolo_runtime::input::Path;

use crate::application::rappel::Rappels;

pub const PATH: &str = "/rappels";

pub fn routes(rappels: Rappels) -> Routes {
    Routes::new()
        .post("/{seance}", Access::Role("admin"), envoyer)
        .summary("Annoncer que la séance va commencer")
        .answers(StatusCode::ACCEPTED)
        .with_state(Arc::new(rappels))
}

async fn envoyer(
    State(rappels): State<Arc<Rappels>>,
    Path(seance): Path<i64>,
) -> Result<StatusCode> {
    rappels.envoyer(seance).await?;
    Ok(StatusCode::ACCEPTED)
}
```

| Morceau | Ce qu'il fait |
|---|---|
| `.post("/{seance}", …)` | Répond à `POST /rappels/1`. Le `1` arrive dans `seance` |
| `Access::Role("admin")` | Seul le personnel peut annoncer |
| `.summary(…)` | La phrase montrée dans Swagger |
| `.answers(StatusCode::ACCEPTED)` | Annonce la réponse 202, « noté » : on ne sait pas qui a vraiment lu |
| `.with_state(…)` | Donne `Rappels` à la fonction, qui le reçoit avec `State` |

```rust modifier modules/agenda/src/application/mod.rs
+pub mod rappel;
 pub mod seance;
```

```rust modifier modules/agenda/src/adapters/http/mod.rs
+pub mod rappel;
 pub mod seance;
```

**4. Le demander dans `build`.** Vous dites ce qu'il vous faut, et `fw` l'apporte :

```rust modifier modules/agenda/src/lib.rs
+use std::sync::Arc;
+
 use imbolo_data::migration::Migrations;
 use imbolo_data::sea_orm::DatabaseConnection;
 use imbolo_runtime::access::Routes;
+use notifications_contract::Notifications;
+
+use adapters::{http::rappel, persistence::seance};
```

```rust modifier modules/agenda/src/lib.rs
-pub fn build(database: DatabaseConnection) -> Module {
+pub fn build(database: DatabaseConnection, notifications: Arc<dyn Notifications>) -> Module {
+    let seances = application::seance::service(seance::repository(database.clone()));
+    let rappels = application::rappel::Rappels {
+        seances,
+        notifications,
+    };
     Module {
-        routes: resources::routes(&database),
+        routes: resources::routes(&database).nest(rappel::PATH, rappel::routes(rappels)),
     }
```

```bash execute
cargo fmt --all
fw generate wiring
```

Lancez l'application, connectez-vous dans le navigateur et restez sur une page :

```bash serveur
fw serve
```

<!-- verifier
curl -sN --max-time 6 -b ../moi.txt --http1.1 http://127.0.0.1:3000/notifications/flux -H 'Connection: Upgrade' -H 'Upgrade: websocket' -H 'Sec-WebSocket-Version: 13' -H 'Sec-WebSocket-Key: c2VpemUtb2N0ZXRzLTE2IQ==' > ../flux.txt &
sleep 2
curl -sf -b ../moi.txt -X POST http://127.0.0.1:3000/api/v1/agenda/rappels/1
wait || true
grep -a 'Contes du soir' ../flux.txt
-->

```bash requete
curl -s -b ../moi.txt -X POST -w '%{http_code}\n' http://127.0.0.1:3000/api/v1/agenda/rappels/1
```

```text attendu
202
```

« Contes du soir va commencer » apparaît dans la page ouverte.

## Votre propre ligne

Pour une discussion ou un dessin à plusieurs, écrivez votre ligne. `Hub` range les personnes qui écoutent :

```rust
Routes::new().socket("/salon", Access::Authenticated, async move |me: Identity, upgrade: Upgrade| {
    let salon = salon.clone();
    upgrade.run(move |socket| salon.follow(me.id, socket))
})
```

| Outil | Rôle |
|---|---|
| `Upgrade` | La demande d'ouvrir la ligne |
| `Socket` | La ligne. `receive` écoute, `send` parle |
| `Hub::new()` | Le groupe de ceux qui écoutent |
| `hub.publish(compte, message)` | Parle à un compte, ou à tous avec `None` |

Appelez `receive` sans arrêt, même si vous n'attendez rien. C'est ainsi que l'on remarque une personne partie.

## Les protections

| Risque | Protection | Réglage |
|---|---|---|
| Un autre site ouvre la ligne | Origine vérifiée | `FW_TRUSTED_ORIGINS` |
| La session a été fermée | Droits revus toutes les 30 secondes | `FW_SOCKET_INTERVAL` |
| Une personne ouvre mille lignes | 20 par personne, 1 000 en tout | `FW_SOCKET_LIMIT_PER_CLIENT`, `FW_SOCKET_LIMIT` |

## L'erreur classique : échouer à cause d'un avis

Dans `Rappels`, prévenir **est** le travail : on rend l'erreur avec `?`. Mais après un achat, l'avis est secondaire :

```rust
// L'achat est fait : un avis perdu ne doit pas l'annuler.
let _ = self.notifications.notify(Some(client), texte).await;
```

Demandez-vous toujours : si l'avis ne part pas, la personne a-t-elle quand même obtenu ce qu'elle voulait ?

## Exercice : le bon moyen

1. « Votre mot de passe a été changé. »
2. « Awa est en train d'écrire… »
3. « Le livre que vous attendiez est arrivé. »

<details>
<summary>Voir la solution</summary>

1. Un message. Si c'est un voleur qui l'a changé, la vraie personne n'est pas connectée.
2. Une notification, sans rien enregistrer. Dans dix secondes, ce ne sera plus vrai.
3. Un message, et la réservation visible dans l'application. Une notification en plus, si la personne est là.

</details>

```bash execute
fw check --only format,architecture,lint
git add --all
git commit --quiet --message "Rappeler une séance en direct"
```

## À retenir

1. Un WebSocket permet à l'application de parler la première.
2. Un avis peut se perdre. L'important est enregistré ailleurs.
3. Un contrat : on le déclare, on l'emploie, on le demande dans `build`.
4. `Some(id)` pour une personne, `None` pour toutes.
