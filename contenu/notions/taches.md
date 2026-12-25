+++
titre = "Les tâches de fond"
resume = "Répondre tout de suite et travailler après, chaque nuit s'il le faut, sans jamais perdre un travail."
minutes = 55
+++

## « Je m'en occupe »

> **Dans la vie.** Vous déposez un livre abîmé. La personne à l'accueil écrit « à réparer » sur une fiche, la met dans la boîte, et vous dit merci. L'atelier videra la boîte plus tard. Si l'atelier est fermé, la fiche attend.

Une **tâche** est cette fiche. Elle est rangée dans la base de données : un redémarrage ne la perd pas.

```schema
La vie d'une tâche
Confiée : écrite dans la base, avec la donnée
Prise : un exécutant la lit et travaille
Réussie : la fiche est jetée
Échouée : remise dans la boîte, pour plus tard
```

Trois mots suffisent :

| Mot | Rôle | Sur la fiche |
|---|---|---|
| `Job` | Ce qu'il y a à faire | « Réparer le livre 12 » |
| `Worker` | Qui sait le faire | L'atelier |
| `Schedule` | Quand recommencer | « Chaque lundi » |

## Les prêts

La bibliothèque prête enfin ses livres :

```bash execute
fw generate resource Pret livre:int lecteur:text courriel:email retour:date rendu:bool --module prets \
  --label Pret=Prêt --label prets=Prêts
```

`livre` est un simple nombre, pas un lien : le livre vit dans un autre module.

Nous voulons deux choses. Un message de confirmation à chaque prêt, sans faire attendre l'accueil. Et chaque matin, la liste des retards.

## Écrire les tâches

Elles vont dans `application`, avec les cas d'usage :

```rust fichier modules/prets/src/application/courrier.rs
//! Messages liés aux prêts.

use std::sync::Arc;

use async_trait::async_trait;
use imbolo_runtime::job::{Attempt, Job, Worker};
use imbolo_runtime::time::{Date, Instant};
use imbolo_runtime::{ErrorKind, Result};
use serde::{Deserialize, Serialize};

use super::pret::{MAXIMUM_PAGE_SIZE, PretService};
use crate::domain::pret::PretSearch;

/// Adresse de l'équipe.
const EQUIPE: &str = "equipe@example.org";

/// Confirmer un prêt au lecteur.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Confirmer {
    pub pret: i64,
}

impl Job for Confirmer {
    const NAME: &'static str = "prets.confirmer";
}

/// Chercher les retards. Rien à préciser.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Retards;

impl Job for Retards {
    const NAME: &'static str = "prets.retards";
}

/// Façon d'écrire à quelqu'un. Le cas d'usage ne sait pas laquelle.
#[async_trait]
pub trait Courrier: Send + Sync {
    async fn ecrire(&self, adresse: &str, sujet: &str, texte: String) -> Result<()>;
}

/// Sait faire les deux tâches.
#[derive(Clone)]
pub struct Facteur {
    pub prets: Arc<PretService>,
    pub courrier: Arc<dyn Courrier>,
}

#[async_trait]
impl Worker<Confirmer> for Facteur {
    async fn run(&self, tache: Confirmer, _: Attempt) -> Result<()> {
        let pret = match self.prets.find(tache.pret).await {
            Ok(pret) => pret.content,
            // Le prêt a été supprimé entre-temps : il n'y a plus rien à confirmer.
            Err(error) if error.kind == ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error),
        };
        let texte = format!("Bonjour {}, retour prévu le {}.", pret.lecteur, pret.retour);
        self.courrier
            .ecrire(&pret.courriel, "Votre prêt", texte)
            .await
    }
}

#[async_trait]
impl Worker<Retards> for Facteur {
    async fn run(&self, _: Retards, _: Attempt) -> Result<()> {
        let en_cours = PretSearch {
            rendu: Some(false),
            ..PretSearch::default()
        };
        let aujourd_hui = Date::from_days(Instant::now().seconds() / 86_400)?;
        let mut retards = Vec::new();
        for page in 0.. {
            let prets = self.prets.list(&en_cours, page, MAXIMUM_PAGE_SIZE).await?;
            if prets.is_empty() {
                break;
            }
            let lignes = prets
                .iter()
                .filter(|pret| pret.content.retour < aujourd_hui)
                .map(|pret| format!("{} : livre {}", pret.content.lecteur, pret.content.livre));
            retards.extend(lignes);
        }
        if retards.is_empty() {
            return Ok(());
        }
        self.courrier
            .ecrire(EQUIPE, "Prêts en retard", retards.join("\n"))
            .await
    }
}
```

### Lire ce fichier

| Morceau | Ce qu'il fait |
|---|---|
| `struct Confirmer` | La fiche. Ses champs sont ce qui est écrit dessus |
| `derive(… Serialize, Deserialize)` | Sait se transformer en texte pour la base, puis revenir |
| `const NAME` | Le nom écrit dans la base. Ne le changez plus : les fiches en attente portent l'ancien |
| `trait Courrier` | La promesse « je sais écrire à quelqu'un », sans dire comment |
| `struct Facteur` | L'ouvrier, avec ses deux outils |
| `impl Worker<Confirmer> for Facteur` | « Je sais traiter cette fiche-là » |
| `async fn run` | Le travail. `tache` est la fiche, relue depuis la base |
| `_: Attempt` | Le numéro de l'essai. `_` dit que l'on ne s'en sert pas ici |
| `return Ok(())` | « C'est fini, jetez la fiche » |
| `return Err(error)` | « Ça n'a pas marché, remettez-la dans la boîte » |

Le `match` du début distingue trois cas : le prêt est là, il a été supprimé, ou la base ne répond pas. Le deuxième n'est pas un échec. Recommencer dix fois ne ferait pas revenir un prêt supprimé.

Regardez `Confirmer` : il ne contient qu'un numéro. L'adresse est relue au moment d'écrire. Ainsi, la fiche ne contient rien de privé, et une adresse corrigée entre-temps est la bonne.

`Retards` lit les prêts par pages de cent, jusqu'à une page vide. Sans cette boucle, le cent-unième prêt serait oublié, et personne ne le remarquerait.

L'envoi réel est un détail technique. Il va dans `adapters` :

```rust fichier modules/prets/src/adapters/poste.rs
//! Écrit par courrier électronique.

use async_trait::async_trait;
use imbolo_mail::{Mailer, Message};
use imbolo_runtime::Result;

use crate::application::courrier::Courrier;

pub struct Poste(pub Mailer);

#[async_trait]
impl Courrier for Poste {
    async fn ecrire(&self, adresse: &str, sujet: &str, texte: String) -> Result<()> {
        let message = Message {
            to: adresse.to_owned(),
            subject: sujet.to_owned(),
            text: texte,
        };
        self.0.send(&message).await
    }
}
```

| Morceau | Ce qu'il fait |
|---|---|
| `struct Poste(pub Mailer)` | Une enveloppe autour de l'outil d'envoi |
| `impl Courrier for Poste` | « Je tiens la promesse demandée par le cas d'usage » |
| `self.0` | Le contenu de l'enveloppe, donc le `Mailer` |
| `.to_owned()` | `adresse` est prêtée. Le message a besoin de sa propre copie |

On emploie `send` et non `send_later`. Si l'envoi échoue, la tâche doit le savoir pour recommencer.

```rust modifier modules/prets/src/application/mod.rs
+pub mod courrier;
 pub mod pret;
```

```rust modifier modules/prets/src/adapters/mod.rs
 pub mod persistence;
+pub mod poste;
```

## Confier la tâche

Le prêt et sa fiche s'écrivent **ensemble**, dans une **transaction** : tout est gardé, ou rien.

```rust modifier modules/prets/src/adapters/persistence/pret.rs
-    self, ActiveValue::Set, DatabaseConnection, PaginatorTrait, QuerySelect, QueryTrait,
-    entity::prelude::*,
+    self, ActiveValue::Set, DatabaseConnection, PaginatorTrait, QuerySelect, QueryTrait,
+    TransactionTrait, entity::prelude::*,
 };
 
+use crate::application::courrier::Confirmer;
 use crate::application::pret::PretRepository;
```

```rust modifier modules/prets/src/adapters/persistence/pret.rs
     async fn insert(&self, content: PretContent) -> imbolo_runtime::Result<Pret> {
-        let saved = row(content).insert(&self.database).await;
-        saved.map(Into::into).map_err(|e| imbolo_data::error(&e))
+        let failed = |error| imbolo_data::error(&error);
+        let transaction = self.database.begin().await.map_err(failed)?;
+        let saved = row(content).insert(&transaction).await.map_err(failed)?;
+        let tache = Confirmer { pret: saved.id };
+        imbolo_data::tasks::add(&transaction, &tache).await?;
+        transaction.commit().await.map_err(failed)?;
+        Ok(saved.into())
     }
```

| Étape | Ce qu'elle fait |
|---|---|
| `self.database.begin()` | Ouvre une parenthèse : rien n'est encore définitif |
| `.insert(&transaction)` | Écrit le prêt **dans** la parenthèse |
| `tasks::add(&transaction, &tache)` | Écrit la fiche dans la même parenthèse |
| `transaction.commit()` | Ferme la parenthèse : les deux deviennent définitifs ensemble |
| `?` avant le `commit` | Une erreur sort de la fonction, et tout ce qui était dans la parenthèse disparaît |

Le piège serait d'écrire `&self.database` à la place de `&transaction` : la ligne serait enregistrée hors de la parenthèse, et resterait même en cas d'échec.

> **Dans la vie.** On ne range pas le livre sans mettre la fiche dans la boîte. Les deux gestes n'en font qu'un.

Si le prêt échoue, aucun message ne part. Si le prêt réussit, le message partira, même après une coupure.

## Dire qui travaille, et quand

```rust modifier modules/prets/src/lib.rs
+use std::sync::Arc;
+
 use imbolo_data::migration::Migrations;
 use imbolo_data::sea_orm::DatabaseConnection;
+use imbolo_data::tasks::Tasks;
+use imbolo_mail::Mailer;
 use imbolo_runtime::access::Routes;
+use imbolo_runtime::job::Schedule;
+
+use application::courrier::{Confirmer, Facteur, Retards};
```

```rust modifier modules/prets/src/lib.rs
     pub routes: Routes,
+    pub tasks: Tasks,
 }
```

```rust modifier modules/prets/src/lib.rs
-pub fn build(database: DatabaseConnection) -> Module {
+pub fn build(database: DatabaseConnection, mailer: Mailer) -> Module {
+    let stockage = adapters::persistence::pret::repository(database.clone());
+    let facteur = Facteur {
+        prets: application::pret::service(stockage),
+        courrier: Arc::new(adapters::poste::Poste(mailer)),
+    };
+    let matin = Schedule::daily(7, 0).zone("Europe/Paris");
     Module {
         routes: resources::routes(&database),
+        tasks: Tasks::new(database)
+            .on::<Confirmer>(facteur.clone())
+            .planned(matin, &Retards, facteur),
     }
 }
```

```toml modifier modules/prets/Cargo.toml
 imbolo-data.workspace = true
+imbolo-mail.workspace = true
 imbolo-runtime.workspace = true
```

`on` dit : « quand cette fiche arrive, c'est lui ». `planned` ajoute : « et fais-la toi-même à cette heure ».

```bash execute
fw generate wiring
fw migrate
```

```bash serveur
fw serve
```

```bash requete
curl -s -b ../moi.txt http://127.0.0.1:3000/api/v1/prets/prets -H 'Content-Type: application/json' \
  -d '{"livre":1,"lecteur":"Paul","courriel":"paul@example.org","retour":"2027-03-01","rendu":false}'
sleep 3
grep -rh 'retour prévu' messages
```

```text attendu
"lecteur":"Paul"
Bonjour Paul, retour prévu le 2027-03-01.
```

La réponse est arrivée tout de suite. Le message a suivi.

## Tous les rendez-vous

| Écriture | Départ |
|---|---|
| `Schedule::every_minutes(15)` | À 0, 15, 30 et 45 |
| `Schedule::daily(7, 0)` | Chaque jour à 7 h |
| `Schedule::weekly(Weekday::Monday, 8, 0)` | Chaque lundi à 8 h |
| `.zone("Europe/Paris")` | L'heure de cette ville. Sans cela, c'est UTC |
| `tasks::add_at(&transaction, &tache, moment)` | Une fois, à partir de ce moment |

Après un arrêt, une tâche planifiée part **une** fois, même si trois matins ont été manqués.

## Quand ça échoue

| Résultat | Suite |
|---|---|
| `Ok(())` | La fiche est jetée |
| Erreur `Unavailable` | Nouvel essai après 1 seconde, 2, 4, jusqu'à 5 minutes, sans limite |
| Autre erreur | Les mêmes délais, puis mise de côté au dixième échec |

`Unavailable` veut dire « l'autre est en panne ». Il reviendra, donc on insiste. Une autre erreur vient sans doute du code : insister ne sert à rien. Le journal le signale, et la fiche reste dans la table `fw_tasks` du module.

## L'erreur classique : ne pas supporter la deuxième fois

Le message part, puis l'ordinateur s'éteint avant de jeter la fiche. Au redémarrage, la tâche recommence : Paul reçoit deux messages. C'est rare, et ici sans gravité. Pour un paiement, ce serait grave.

Écrivez une tâche que l'on peut refaire sans dommage. On dit qu'elle est **idempotente**. Mieux vaut « mettre la carte à 10 livres » que « ajouter 1 livre à la carte ». `attempt.id` reste le même à chaque essai : un service de paiement sait s'en servir pour ne débiter qu'une fois.

## Exercice : le rappel

La veille du retour, le lecteur doit recevoir un rappel. Écrivez la tâche `Rappeler`, et la ligne qui la confie. Un livre déjà rendu ne donne aucun message.

<details>
<summary>Voir la solution</summary>

Dans `courrier.rs`, la fiche garde le numéro du prêt et la date prévue :

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rappeler {
    pub pret: i64,
    pub retour: Date,
}

impl Job for Rappeler {
    const NAME: &'static str = "prets.rappeler";
}

#[async_trait]
impl Worker<Rappeler> for Facteur {
    async fn run(&self, tache: Rappeler, _: Attempt) -> Result<()> {
        let pret = match self.prets.find(tache.pret).await {
            Ok(pret) => pret.content,
            Err(error) if error.kind == ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error),
        };
        // Rendu, ou prolongé : ce rappel n'a plus de sens.
        if pret.rendu || pret.retour != tache.retour {
            return Ok(());
        }
        let texte = format!("Bonjour {}, votre livre est à rendre demain.", pret.lecteur);
        self.courrier.ecrire(&pret.courriel, "À demain", texte).await
    }
}
```

Dans `insert`, notez la date avant de donner `content`, puis confiez la tâche avant `commit` :

```rust
let retour = content.retour;
// … le prêt est enregistré ici …
let veille = Instant::from_seconds((retour.days() - 1) * 86_400)?;
let rappel = Rappeler { pret: saved.id, retour };
imbolo_data::tasks::add_at(&transaction, &rappel, veille).await?;
```

Et dans `build`, dites qui travaille : `.on::<Rappeler>(facteur.clone())`.

| Morceau | Pourquoi |
|---|---|
| `retour: Date` dans la fiche | Pour savoir, le moment venu, si la date a changé |
| `pret.rendu \|\| …` | « Ou » : une seule des deux raisons suffit pour se taire |
| `(retour.days() - 1) * 86_400` | La veille, en secondes. Un jour en compte 86 400 |
| `add_at` au lieu de `add` | La fiche attend cette heure avant d'être prise |

On n'annule jamais une fiche : on relit le prêt au dernier moment. S'il est rendu, supprimé ou prolongé, l'ancien rappel se tait. Pour prévenir à la nouvelle date, `update` doit confier une nouvelle tâche, seulement si la date a changé.

</details>

```bash execute
cargo fmt --all
fw check --only format,architecture,lint
cargo test --quiet -p prets
git add --all
git commit --quiet --message "Prêter des livres et confirmer par message"
```

## À retenir

1. Une tâche est rangée dans la base, avec la donnée qui la justifie.
2. Elle contient un numéro, jamais un secret.
3. Elle peut être faite deux fois : écrivez-la pour cela.
4. `on` pour réagir, `planned` pour un rendez-vous.
