+++
titre = "Les tests"
resume = "Écrire une preuve que la machine relira à chaque changement, au bon endroit et sans effort inutile."
minutes = 45
+++

## La liste avant le départ

> **Dans la vie.** Avant de partir en vacances, vous vérifiez le gaz, la porte et les fenêtres. Le faire de tête fonctionne, jusqu'au jour où l'on oublie. Une liste n'oublie jamais.

Un **test** est une ligne de cette liste, que la machine vérifie seule. Il ne prouve pas que tout est juste. Il prouve que **ce cas-là** marche encore.

Vous en avez déjà beaucoup. `fw` en a écrit pour chaque ressource, et ils ont signalé, dans la leçon sur les relations, qu'une promesse de la base avait changé.

## Trois étages

```schema
Du plus rapide au plus complet
La règle : une fonction, sans base ni réseau
Le cas d'usage : avec de faux voisins
Le voyage : la vraie application, par ses adresses
```

| Étage | Où | Durée | Répond à |
|---|---|---|---|
| Règle | Dans `domain`, à côté du code | Un millième de seconde | Le calcul est-il juste ? |
| Cas d'usage | Dans `application` | Un millième de seconde | Les étapes sont-elles bonnes ? |
| Voyage | `app/tests` | Une seconde | Tout tient-il ensemble ? |

Écrivez beaucoup de petits tests en bas, et quelques-uns en haut.

## Tester une règle

La tâche du matin cherche les retards. Le calcul est caché au milieu d'autre chose. Sortons-le : une règle qui a un nom se teste facilement.

```rust modifier modules/prets/src/domain/pret.rs
 impl PretContent {
+    /// Le jour du retour n'est pas encore un retard.
+    #[must_use]
+    pub fn en_retard(&self, aujourd_hui: imbolo_runtime::time::Date) -> bool {
+        !self.rendu && self.retour < aujourd_hui
+    }
+
     /// Rend chaque champ incorrect avec son explication. Ajouter ici les règles du projet.
```

```rust modifier modules/prets/src/application/courrier.rs
-                .filter(|pret| pret.content.retour < aujourd_hui)
+                .filter(|pret| pret.content.en_retard(aujourd_hui))
```

Le test va à la fin du même fichier :

```bash execute
cat >> modules/prets/src/domain/pret.rs <<'FIN'

#[cfg(test)]
mod tests {
    use super::*;

    fn pret(retour: &str, rendu: bool) -> PretContent {
        PretContent {
            livre: 1,
            lecteur: "Awa".to_owned(),
            courriel: "awa@example.org".to_owned(),
            retour: retour.parse().unwrap(),
            rendu,
        }
    }

    #[test]
    fn le_retard_commence_le_lendemain() {
        let aujourd_hui = "2027-03-01".parse().unwrap();
        assert!(pret("2027-02-28", false).en_retard(aujourd_hui));
        assert!(!pret("2027-03-01", false).en_retard(aujourd_hui));
        assert!(!pret("2027-03-02", false).en_retard(aujourd_hui));
    }

    #[test]
    fn un_livre_rendu_n_est_jamais_en_retard() {
        let aujourd_hui = "2027-03-01".parse().unwrap();
        assert!(!pret("2020-01-01", true).en_retard(aujourd_hui));
    }
}
FIN
cargo test --quiet -p prets
```

```text attendu
test result: ok. 5 passed
```

Deux sont à vous, et `fw` avait écrit les trois autres avec la ressource.

### Lire ce test

| Morceau | Ce qu'il fait |
|---|---|
| `#[cfg(test)]` | Ce qui suit n'existe que pendant les tests. L'application en ligne ne le contient pas |
| `use super::*;` | Emploie ce qui est écrit au-dessus, dans le même fichier |
| `fn pret(retour, rendu)` | Un raccourci : le test ne montre que les deux valeurs qui comptent |
| `.parse().unwrap()` | Transforme le texte en date. `unwrap` arrête le test si la date est mal écrite |
| `#[test]` | « Ceci est un test, lance-le » |
| `assert!(…)` | Cela doit être vrai, sinon le test échoue |
| `assert!(!…)` | Cela doit être faux : `!` veut dire « non » |

Le nom du test est une phrase. Le jour où il échoue, elle s'affiche dans le terminal et dit ce qui est cassé.

Trois dates : la veille, le jour même, le lendemain. C'est sur les **bords** que les erreurs se cachent.

Remarquez que « aujourd'hui » est donné à la fonction. Si elle lisait l'horloge elle-même, le test réussirait en février et échouerait en mars.

## Tester un voyage

```rust fichier app/tests/emprunt.rs
//! Un emprunt, du guichet au catalogue.

mod support;

use std::time::Duration;

use serde_json::json;
use support::App;

#[tokio::test]
async fn un_livre_prete_n_est_plus_disponible() {
    // Préparer : un livre disponible.
    let mut app = App::start();
    app.login_as_administrator().await;
    let auteur = json!({ "nom": "Awa", "naissance": "1980-01-01" });
    let (_, auteur) = app.post("/api/v1/catalogue/auteurs", auteur).await;
    let livre = json!({
        "titre": "Le fleuve", "pages": 120, "disponible": true, "auteur_id": auteur["id"]
    });
    let (_, livre) = app.post("/api/v1/catalogue/livres", livre).await;

    // Agir : le prêter.
    let pret = json!({
        "livre": livre["id"], "lecteur": "Paul", "courriel": App::unique_email(),
        "retour": "2027-03-01", "rendu": false
    });
    let (status, reponse) = app.post("/api/v1/prets/prets", pret).await;
    assert_eq!(status, 201, "{reponse}");

    // Vérifier : le catalogue l'apprend un court instant après.
    let adresse = format!("/api/v1/catalogue/livres/{}", livre["id"]);
    for _ in 0..100 {
        if app.get(&adresse).await.1["disponible"] == json!(false) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("le catalogue n'a pas appris le prêt");
}
```

```bash execute
cargo test --quiet -p bibliotheque --test emprunt
```

```text attendu
test result: ok. 1 passed
```

**Préparer, agir, vérifier.** Presque tous les tests ont ces trois temps.

| Morceau | Ce qu'il fait |
|---|---|
| `mod support;` | Apporte `App`, écrit dans `app/tests/support` |
| `#[tokio::test]` | Un test qui peut attendre avec `.await` |
| `json!({ … })` | Écrit du JSON directement dans Rust |
| `let (_, auteur) = …` | `post` rend deux choses, le numéro et le contenu. `_` veut dire « le premier ne m'intéresse pas » |
| `auteur["id"]` | Prend une valeur dans le JSON reçu |
| `assert_eq!(status, 201, "{reponse}")` | Les deux doivent être égaux. En cas d'échec, montre la réponse |
| `panic!(…)` | Fait échouer le test avec cette phrase |

La boucle attend au plus cinq secondes, et s'arrête dès que c'est bon. Une pause fixe serait trop courte sur une machine lente, et trop longue partout ailleurs.

## Ce que sait faire `App`

`App` démarre votre vraie application, sur un port libre, avec une base neuve et vide. Tout disparaît à la fin.

| Fonction | Rôle |
|---|---|
| `App::start()` | Démarre l'application |
| `login_as_administrator()` | Entre avec le rôle `admin` |
| `register(adresse, mot_de_passe)` | Crée un compte ordinaire |
| `login(adresse, mot_de_passe)` | Entre avec ce compte |
| `App::unique_email()` | Une adresse jamais utilisée |
| `get`, `post`, `put`, `delete` | Parle à l'API, rend le code et le JSON |
| `upload(…)` | Envoie un fichier |
| `header(chemin, nom)` | Lit un en-tête |
| `page(chemin)` | Ouvre une page, comme un navigateur |
| `submit(chemin, champs)` | Envoie un formulaire |
| `token(adresse)` | Retire le lien d'un message reçu |

Ces fichiers sont à vous. Ajoutez-y vos propres raccourcis.

## Lancer

| Commande | Lance |
|---|---|
| `cargo test -p prets` | Un module |
| `cargo test --workspace` | Tout |
| `cargo test --test emprunt` | Un fichier d'`app/tests` |
| `cargo test retard` | Les tests dont le nom contient « retard » |
| `fw check --only tests` | Tout, avec les services séparés s'il y en a |

`BASE_URL` vise une application déjà ouverte, par exemple une copie d'essai en ligne. Ne lui donnez jamais l'adresse de la vraie : les tests y créeraient de faux livres.

## Que faut-il tester ?

1. Une règle qui ferait perdre de l'argent, du temps ou la confiance.
2. Chaque défaut trouvé. Écrivez le test qui échoue, puis corrigez. Il ne reviendra pas.
3. Les refus. Une personne sans droit est-elle bien arrêtée ?

Ne testez pas que SQLite sait enregistrer, ni que Rust sait additionner. D'autres l'ont fait.

## L'erreur classique : un test qui ne peut pas échouer

Un test vert rassure, même s'il ne vérifie rien. Une fois écrit, cassez exprès le code : remplacez `<` par `<=` dans `en_retard`. Si rien ne devient rouge, le test est inutile. Ici, le jour même du retour l'attrape :

```bash execute
sed -i 's/self.retour < aujourd_hui/self.retour <= aujourd_hui/' modules/prets/src/domain/pret.rs
cargo test --quiet -p prets || true
sed -i 's/self.retour <= aujourd_hui/self.retour < aujourd_hui/' modules/prets/src/domain/pret.rs
```

```text attendu
le_retard_commence_le_lendemain
test result: FAILED
```

## Exercice : le refus

Écrivez un test qui prouve qu'une personne sans rôle ne peut pas prêter un livre.

<details>
<summary>Voir la solution</summary>

À la fin de `app/tests/emprunt.rs` :

```bash execute
cat >> app/tests/emprunt.rs <<'FIN'

#[tokio::test]
async fn un_lecteur_ne_prete_pas_de_livre() {
    let mut app = App::start();
    let adresse = App::unique_email();
    app.register(&adresse, "une-phrase-pour-ce-test").await;
    assert_eq!(app.login(&adresse, "une-phrase-pour-ce-test").await, 200);
    let (status, _) = app.post("/api/v1/prets/prets", json!({})).await;
    assert_eq!(status, 403);
}
FIN
cargo test --quiet -p bibliotheque --test emprunt
```

Le corps est vide, et la réponse est quand même 403, pas 422. Le droit est vérifié **avant** la donnée : un inconnu n'apprend même pas quels champs existent.

</details>

```bash execute
fw check --only format,architecture,lint
git add --all
git commit --quiet --message "Prouver les retards et les emprunts"
```

## À retenir

1. Préparer, agir, vérifier.
2. Beaucoup de tests de règles, quelques voyages complets.
3. Visez les bords, les refus et les défauts déjà rencontrés.
4. Un test que l'on n'a jamais vu échouer ne prouve rien.
