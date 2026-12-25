+++
titre = "Le contrôleur"
resume = "Comprendre la fonction qui lit une demande et rend une réponse, puis en écrire une."
minutes = 30
+++

## Le serveur du restaurant

> **Dans la vie.** Au restaurant, le serveur écoute votre commande, l'écrit pour la cuisine, puis vous apporte l'assiette. Il ne cuisine pas. S'il se met à cuisiner, plus personne ne sert en salle.

Le **contrôleur** est ce serveur. C'est la fonction que la route appelle quand quelqu'un ouvre une adresse.

```schema
Vous êtes ici : juste après la route
La route : reconnaît l'adresse et vérifie le droit
Le contrôleur : lit la demande, appelle le service, écrit la réponse
Le service : applique les règles
Le repository : lit ou écrit dans la base
```

Dans Imbolo, un contrôleur est une simple fonction `async`. Il n'y a ni classe à écrire, ni nom obligatoire. En anglais, vous lirez aussi *handler*, « celui qui s'en occupe ».

## Son rôle : traduire

Une demande web est faite de textes : une adresse, du JSON, un formulaire. Le métier travaille avec des valeurs Rust : un nombre, un auteur, une date. Le contrôleur traduit dans les deux sens.

```schema
Les trois gestes d'un contrôleur
Lire : prendre le numéro, le JSON ou le formulaire
Demander : appeler une seule fonction du service
Répondre : transformer le résultat en JSON, en page ou en numéro
```

| C'est son travail | Ce n'est pas son travail |
|---|---|
| Lire `12` dans `/auteurs/12` | Décider si l'auteur 12 peut être supprimé |
| Transformer le JSON reçu en `AuteurContent` | Vérifier que le nom n'est pas vide |
| Répondre 201 après un ajout | Écrire une requête vers la base |

## Pourquoi c'est important

La même action sert souvent à plusieurs endroits : l'API, une page, une tâche de nuit. Chacun a **son** contrôleur, et tous appellent **le même** service.

```schema
Deux entrées, une seule règle
L'API : le contrôleur lit du JSON
La page : le contrôleur lit un formulaire
Le service : la règle, écrite une seule fois
```

Si la règle était dans le contrôleur, il faudrait la recopier. Le jour où elle change, on oublie toujours une copie.

## Où il se trouve

| Fichier | Ses contrôleurs |
|---|---|
| `adapters/http/auteur.rs` | Ceux de l'API : ils rendent du JSON |
| `adapters/http/auteur_pages.rs` | Ceux des pages : ils rendent du HTML |

Ouvrez le premier. Vous y trouvez cinq fonctions : `list`, `find`, `create`, `update` et `delete`.

## Lire un contrôleur, mot par mot

Voici celui qui ajoute un auteur :

```rust
async fn create(
    State(service): Service,
    Input(request): Input<AuteurRequest>,
) -> Result<(StatusCode, Json<AuteurResponse>)> {
    let created = service.create(request.into()).await?;
    Ok((StatusCode::CREATED, Json(created.into())))
}
```

**Les paramètres** disent ce dont il a besoin. Imbolo les remplit avant de l'appeler.

| Morceau | Ce qu'il veut dire |
|---|---|
| `async fn create` | Une fonction qui peut attendre la base sans bloquer les autres visiteurs |
| `State(service): Service` | « Donnez-moi le service des auteurs », préparé au démarrage |
| `Input(request)` | « Lisez le JSON envoyé » |
| `Input<AuteurRequest>` | « Il doit avoir la forme de `AuteurRequest` ». Sinon la réponse est 422, et cette fonction n'est pas appelée |

**Le corps** contient deux lignes :

| Morceau | Ce qu'il veut dire |
|---|---|
| `request.into()` | Transforme la demande en contenu du métier, `AuteurContent` |
| `service.create(…)` | Demande au service. Toute la réflexion est là-bas |
| `.await` | Attend la réponse |
| `?` | En cas d'erreur, s'arrête et la rend tout de suite |

**La réponse** est annoncée par le type après la flèche `->` :

| Morceau | Ce qu'il veut dire |
|---|---|
| `Result<…>` | Cela peut réussir ou échouer |
| `StatusCode::CREATED` | Le numéro 201, « créé » |
| `Json(created.into())` | L'auteur créé, transformé en `AuteurResponse`, puis en JSON |

## Ce qui se passe, dans l'ordre

```schema
Un ajout réussi
Le navigateur : envoie {"nom":"Aya Mba"}
Input : lit le JSON et vérifie sa forme
create : transforme et appelle le service
Le service : vérifie les règles et enregistre
create : prépare 201 et l'auteur en JSON
```

Et quand cela se passe mal :

| Problème | Qui le voit | Réponse |
|---|---|---|
| Le JSON est mal écrit, ou un champ manque | `Input`, avant votre fonction | 422 |
| Le nom est vide | Le service | 422 |
| L'auteur demandé n'existe pas | Le service | 404 |
| La base est arrêtée | Le repository | 503, et le détail dans le journal |

Le contrôleur n'écrit aucun de ces cas. Le `?` transporte l'erreur, et Imbolo choisit le numéro d'après sa famille.

## Demande, contenu, réponse : trois structures

Le même auteur porte trois habits :

```schema
Un auteur change d'habit en chemin
AuteurRequest : ce que la personne a le droit d'envoyer
AuteurContent : ce que le métier manipule
Auteur : le contenu et son numéro
AuteurResponse : ce que la personne a le droit de lire
```

Pourquoi ne pas en garder un seul ? Pour décider ce qui entre et ce qui sort. Si l'on ajoute un jour une note privée à l'auteur, elle n'apparaît dans aucune réponse tant que vous ne l'écrivez pas dans `AuteurResponse`.

> **Dans la vie.** Votre dossier médical, votre ordonnance et votre facture parlent de la même visite. On ne donne pas le dossier complet à la caisse.

On appelle souvent ces habits des **DTO**, *Data Transfer Object*, « objet qui sert au transport ».

## Écrire le vôtre

La bibliothèque colle une étiquette sur chaque rayon. L'imprimante ne comprend pas le JSON : elle veut une ligne de texte.

**Premier geste : la fonction.** Elle réemploie `service.find`, qui existe déjà.

```rust modifier modules/catalogue/src/adapters/http/auteur.rs
+/// Une ligne de texte, pour l'imprimante d'étiquettes.
+async fn etiquette(State(service): Service, Path(id): Path<i64>) -> Result<String> {
+    let auteur = service.find(id).await?;
+    Ok(format!("Rayon : {}\n", auteur.content.nom))
+}
+
 async fn create(
```

| Morceau | Ce qu'il veut dire |
|---|---|
| `Path(id): Path<i64>` | « Prenez le nombre écrit dans l'adresse » |
| `Result<String>` | La réponse est un texte, ou une erreur |
| `format!("Rayon : {}\n", …)` | Place le nom dans la phrase. `\n` va à la ligne |

**Second geste : la route**, qui relie une adresse à cette fonction.

```rust modifier modules/catalogue/src/adapters/http/auteur.rs
         .get("/{id}", READ, find)
         .summary("Auteur : lire")
         .returns::<AuteurResponse>(StatusCode::OK)
+        .get("/{id}/etiquette", READ, etiquette)
+        .summary("Auteur : étiquette à imprimer")
+        .answers(StatusCode::OK)
```

```bash serveur
fw serve
```

Ajoutons une autrice, puis imprimons l'étiquette de la première, Aya Mba :

```bash requete
A=http://127.0.0.1:3000/api/v1/catalogue/auteurs
curl -s -w ' %{http_code}\n' -b ../moi.txt $A -H 'Content-Type: application/json' \
  -d '{"nom":"Nadia Sow","naissance":"1985-11-02"}'
curl -s -w '%{http_code}\n' -b ../moi.txt $A/1/etiquette
curl -s -w ' %{http_code}\n' -b ../moi.txt $A/999/etiquette
```

```text attendu
"nom":"Nadia Sow"
201
Rayon : Aya Mba
200
auteur 999 introuvable
404
```

<!-- verifier
A=http://127.0.0.1:3000/api/v1/catalogue/auteurs
curl -sf -b ../moi.txt -X DELETE $A/$(curl -sf -b ../moi.txt "$A?search=Nadia" | grep -o '"id":[0-9]*' | cut -d: -f2)
-->

Vous n'avez pas écrit le 404 : `service.find` le dit déjà, et `?` l'a transporté.

## Ce qu'un contrôleur peut rendre

| Type | Pour |
|---|---|
| `Json<AuteurResponse>` | Des données, avec le numéro 200 |
| `(StatusCode, Json<…>)` | Des données et un autre numéro |
| `StatusCode` | Un numéro seul, comme 204 après une suppression |
| `Page<ListPage>` | Une page HTML |
| `Redirect` | « Allez voir à cette adresse » |
| `String` | Du texte simple |

Entourez-le de `Result<…>` dès que l'action peut échouer. C'est presque toujours le cas.

## L'erreur classique : le contrôleur qui cuisine

```rust
// À éviter
async fn create(…) -> Result<…> {
    if request.nom.trim().is_empty() {
        return Err(…);
    }
    if request.nom.len() > 255 {
        return Err(…);
    }
    …
}
```

L'API est protégée, mais la page d'ajout ne l'est pas : elle a son propre contrôleur. Déplacez ces lignes vers le domaine, que le service interroge. Les deux entrées sont alors protégées.

Un repère simple : un contrôleur qui contient un `if` sur une règle du métier en fait trop.

## Exercice : l'initiale du rayon

L'imprimante veut maintenant `M | Aya Mba`, où `M` est donné dans l'adresse : `/auteurs/1/etiquette/M`. Écrivez seulement la signature du contrôleur, c'est-à-dire son nom, ses paramètres et ce qu'il rend.

<details>
<summary>Voir la solution</summary>

```rust
async fn etiquette_rangee(
    State(service): Service,
    Path((id, lettre)): Path<(i64, char)>,
) -> Result<String>
```

Avec deux morceaux dans l'adresse, `Path` les reçoit ensemble, dans l'ordre. `char` accepte une seule lettre : `/etiquette/Mba` est refusé avant d'entrer.

</details>

```bash execute
cargo fmt --all
fw check --only format,architecture,lint
git add --all
git commit --quiet --message "Imprimer les étiquettes"
```

## À retenir

1. Le contrôleur lit, demande, répond. Il ne décide pas.
2. Ses paramètres disent ce qu'il lui faut, Imbolo les prépare et les vérifie.
3. `?` transporte l'erreur, Imbolo choisit le numéro.
4. Une API et une page ont chacune leur contrôleur, et partagent le même service.
