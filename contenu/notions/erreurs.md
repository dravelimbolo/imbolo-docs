+++
titre = "Vérifier et répondre aux erreurs"
resume = "Écrire une règle une seule fois, choisir la bonne sorte d'erreur, et ne jamais montrer ses secrets."
minutes = 25
+++

## Dire non, avec une raison

> **Dans la vie.** « Non. » ne vous aide pas. « Non, il manque votre signature en bas » vous fait gagner une journée.

Une bonne erreur répond à trois questions : quoi, où, et que faire.

```schema
Où chaque contrôle se fait
Le type : est-ce un nombre, une date ?
Le domaine : la valeur a-t-elle un sens ?
Le service : l'élément lié existe-t-il ?
La base : le dernier rempart, comme une valeur en double
```

## Une règle du métier

Elle s'écrit dans `domain`, une seule fois. L'API et les pages la suivent toutes les deux.

```rust modifier modules/catalogue/src/domain/livre.rs
         let mut check = imbolo_runtime::rule::Check::new();
+        if self.pages < 1 {
+            check.refuse("pages", "un livre a au moins une page");
+        }
```

`check` ramasse les erreurs, une par champ. `refuse` prend le nom du champ, puis la phrase à montrer. Avec l'attribut `min=1` dans la commande, `fw` aurait écrit une règle semblable, avec la phrase « 1 au minimum ». L'écrire à la main permet de choisir ses mots.

```bash serveur
fw serve
```

```bash requete
curl -s -w '\n%{http_code}\n' -b ../moi.txt http://127.0.0.1:3000/api/v1/catalogue/livres \
  -H 'Content-Type: application/json' -d '{"titre":" ","pages":0,"disponible":true,"auteur_id":1}'
```

```text attendu
"kind":"invalid"
"pages":"un livre a au moins une page"
"titre":"est obligatoire"
422
```

| Partie de la réponse | Pour qui |
|---|---|
| Le numéro `422` | Tous les programmes |
| `kind` | Votre client : une valeur stable, à comparer |
| `message` | La personne : une phrase, qui peut changer |
| `fields` | Le formulaire : une erreur par champ |

Suivons cette demande. Le titre ne contient qu'un espace, et le livre a zéro page. Le JSON est bien écrit et les types sont justes : la première porte laisse passer. Le domaine trouve **deux** problèmes et les rend ensemble. Le service s'arrête là : il ne cherche pas l'auteur, et la base n'est jamais appelée.

Pourquoi tout rendre d'un coup ? Une personne qui corrige le titre, envoie, puis découvre une seconde erreur, perd patience. Deux erreurs connues ensemble se corrigent en une fois.

## Toutes les sortes d'erreurs

Vous choisissez une famille, Imbolo en déduit le numéro.

| `ErrorKind` | Numéro | Quand | Dans la bibliothèque |
|---|---|---|---|
| `Invalid` | 422 | Une valeur est incorrecte | Un livre sans titre |
| `NotFound` | 404 | La chose n'existe pas | Le livre 999 |
| `Conflict` | 409 | Correct, mais impossible maintenant | Ce livre est déjà prêté |
| `Unauthenticated` | 401 | Qui êtes-vous ? | Pas de carte |
| `Forbidden` | 403 | On vous connaît, et c'est non | La réserve |
| `TooLarge` | 413 | L'envoi est trop gros | Une image de 200 Mo |
| `TooManyRequests` | 429 | Trop vite | Cent mots de passe essayés |
| `Unavailable` | 503 | Quelque chose dont on dépend est arrêté | La base ne répond pas |
| `Internal` | 500 | Une panne imprévue | Un défaut du programme |

Deux façons de les créer :

```rust
// Une seule raison.
Err(Error::new(ErrorKind::Conflict, "ce livre est déjà prêté"))

// Une raison par champ.
Err(Error::invalid_fields([("titre", "est obligatoire")]))
```

401 et 403 se confondent souvent. 401 : « montrez votre carte ». 403 : « votre carte ne donne pas accès à cet étage ».

## Le point d'interrogation

En Rust, `?` veut dire « si c'est une erreur, arrête-toi ici et rends-la ». Une fonction du service se lit alors comme une liste d'étapes :

```rust
pub async fn create(&self, content: LivreContent) -> Result<Livre> {
    check(&content)?;
    self.check_links(&content).await?;
    let item = self.repository.insert(content).await?;
    note(Deed::added(RESOURCE, item.id, &item.content.titre));
    Ok(item)
}
```

La leçon [Gérer les erreurs](/rust/gerer-les-erreurs/) explique ce signe en détail.

## Ce que voit un navigateur

La même erreur devient une page pour une personne, et du JSON pour un programme :

| Situation | Dans un navigateur |
|---|---|
| 401 | La page de connexion, puis retour à la page voulue |
| 403, 404, 500, 503 | La page `interface/templates/erreur.html` |
| 422 dans un formulaire | Le formulaire, avec sa saisie et ses erreurs |

## Ce que l'on ne montre jamais

Une panne de la base donne au visiteur « la base de données est momentanément indisponible ». Le vrai détail va dans le journal, que vous seul lisez.

> **Dans la vie.** Le panneau du magasin dit « Fermé pour travaux ». Il ne dit pas quelle serrure est cassée.

Un message détaillé aide surtout la personne qui cherche une faille : nom d'une table, chemin d'un fichier, version d'un outil.

## L'erreur classique : `unwrap` dans l'application

`unwrap()` veut dire « je suis sûr, et sinon tout s'arrête ». Dans un test, c'est très bien. Dans une route, la personne reçoit une panne sans explication. `fw check` refuse `unwrap` en dehors des tests. Transformez plutôt l'absence en erreur claire :

```rust
self.repository.find(id).await?.ok_or_else(|| missing(id))
```

## Exercice : tester la règle

Prouvez qu'un livre de zéro page est refusé. Le test va à la fin de `domain/livre.rs`.

<details>
<summary>Voir la solution</summary>

```rust modifier modules/catalogue/src/domain/livre.rs
         ("disponible", Self::Disponible),
     ];
 }
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+
+    #[test]
+    fn refuse_un_livre_sans_page() {
+        let livre = LivreContent {
+            titre: "Le fleuve".to_owned(),
+            pages: 0,
+            disponible: true,
+            auteur_id: 1,
+        };
+        let errors = livre.errors();
+        assert_eq!(errors.len(), 1);
+        assert_eq!(errors[0].0, "pages");
+    }
+}
```

| Morceau | Ce qu'il fait |
|---|---|
| `LivreContent { … }` | Un livre correct partout, sauf une valeur |
| `errors.len()` | Le nombre d'erreurs. Une seule est attendue, sinon une autre règle s'est déclenchée |
| `errors[0].0` | La première erreur, puis son premier élément : le nom du champ |

Le test ne lance ni serveur ni base : une règle du domaine est une simple fonction.

</details>

```bash execute
cargo test --quiet -p catalogue
git add --all
git commit --quiet --message "Refuser un livre sans page"
```

## À retenir

1. Une règle s'écrit une fois, dans `domain`.
2. La famille d'erreur choisit le numéro : `Invalid` 422, `NotFound` 404, `Conflict` 409.
3. Le visiteur lit une phrase utile, le détail reste dans le journal.
