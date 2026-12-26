+++
titre = "Le modèle et l'entité"
resume = "Décrire une chose de la vie réelle en Rust, ses champs, ses règles, et la suivre jusqu'à la table."
minutes = 35
+++

## La fiche et la personne

> **Dans la vie.** La fiche d'une lectrice n'est pas la lectrice. Elle garde ce que la bibliothèque a besoin de savoir : son nom, sa date de naissance. Pas sa couleur préférée. Choisir les cases de la fiche, c'est faire un modèle.

Un **modèle** est la description d'une chose dans votre programme. Un auteur, un livre, une commande.

Une **entité** est une chose que l'on reconnaît par son **numéro**, même si tout le reste change. Aya Mba peut changer de nom : l'auteur 1 reste l'auteur 1.

```schema
De la vie réelle au programme
La chose : une autrice, avec toute sa vie
Le choix : ce qui compte pour la bibliothèque
Le modèle : un nom, une date de naissance
L'entité : ce modèle, avec un numéro
```

## Pourquoi tout commence ici

Quand on crée une application, le modèle est la première décision. Les autres pièces en découlent.

```schema
Ce que le modèle décide pour les autres
La table : ses colonnes
Le formulaire : ses champs
L'API : ce qu'elle reçoit et rend
Les règles : ce qui est permis
```

Un champ oublié se rajoute, avec une [migration](/notions/migrations/). Un champ mal choisi se paie longtemps : un âge enregistré est faux un an plus tard, alors qu'une date de naissance reste vraie.

## Où il se trouve

Dans `modules/catalogue/src/domain/auteur.rs`. C'est le **domaine** : le centre de l'application, qui ne connaît ni le web, ni la base.

```rust
/// Auteur enregistré.
pub struct Auteur {
    pub id: i64,
    pub content: AuteurContent,
}

/// Informations choisies par l'utilisateur.
pub struct AuteurContent {
    pub nom: String,
    pub naissance: Option<imbolo_runtime::time::Date>,
}
```

| Morceau | Ce qu'il veut dire |
|---|---|
| `struct AuteurContent` | Les cases que la personne remplit |
| `nom: String` | Un texte, toujours présent |
| `naissance: Option<…>` | Une date, ou rien. Le type oblige à penser au second cas |
| `struct Auteur` | Un auteur déjà enregistré : un numéro et un contenu |
| `id: i64` | Son numéro, choisi par la base |
| `pub` | Lisible par le reste du module |

Pourquoi deux structures ? Avant l'enregistrement, un auteur n'a pas encore de numéro. Une fonction qui reçoit un `Auteur` est donc certaine qu'il existe vraiment.

> **Dans la vie.** Un formulaire d'inscription rempli et une carte de lecteur contiennent les mêmes informations. Seule la carte porte un numéro.

## Une chose, quatre visages

Voici ce qui trouble le plus au début : le mot « auteur » apparaît dans plusieurs structures. Chacune sert à un endroit.

```schema
Le voyage d'un auteur
AuteurRequest : ce que le navigateur envoie
AuteurContent : ce que les règles vérifient
Model : la ligne de la table
AuteurResponse : ce que le navigateur reçoit
```

| Structure | Dossier | Répond à |
|---|---|---|
| `Auteur` et `AuteurContent` | `domain` | Qu'est-ce qu'un auteur ? |
| `Model` | `adapters/persistence` | Comment est-il rangé ? |
| `AuteurRequest` | `adapters/http` | Que peut-on m'envoyer ? |
| `AuteurResponse` | `adapters/http` | Que puis-je montrer ? |

Le passage de l'une à l'autre est écrit en clair, champ par champ :

```rust
impl From<Model> for Auteur {
    fn from(row: Model) -> Self {
        Self {
            id: row.id,
            content: AuteurContent {
                nom: row.nom,
                naissance: row.naissance.map(Into::into),
            },
        }
    }
}
```

| Morceau | Ce qu'il veut dire |
|---|---|
| `impl From<Model> for Auteur` | « Voici comment une ligne devient un auteur » |
| `row.nom` | La colonne `nom` de cette ligne |
| `.map(Into::into)` | S'il y a une date, la convertit du type de la base à celui du métier |

C'est grâce à ce passage que `.into()`, vu dans le contrôleur et le repository, sait quoi faire.

Dans d'autres outils, une seule classe joue ces quatre rôles et s'appelle « modèle ». C'est plus court le premier jour. Ici, renommer une colonne ne change pas votre API, et une colonne secrète ne sort pas toute seule.

## Du champ à la colonne

| Dans `fw generate` | Dans le modèle | Dans la table |
|---|---|---|
| `nom:text` | `String` | Texte, 255 lettres au plus |
| `naissance:date?` | `Option<Date>` | Date, vide permis |
| `pages:int` | `i64` | Entier |
| `prix:decimal` | `Decimal<2>` | Entier, en centimes |
| `disponible:bool` | `bool` | Vrai ou faux |
| `auteur:Auteur` | `auteur_id: i64` | Entier, qui désigne une ligne d'une autre table |

Les leçons [sur les champs](/notions/champs/) et [sur les entités complètes](/notions/types/) les présentent tous.

## Les règles vivent avec le modèle

Un modèle n'est pas une boîte vide. Il sait dire s'il est correct :

```rust
impl AuteurContent {
    pub fn errors(&self) -> Vec<(&'static str, String)> {
        let mut check = imbolo_runtime::rule::Check::new();
        check.text("nom", self.nom.as_str()).required().maximum(255);
        check.errors()
    }
}
```

| Morceau | Ce qu'il veut dire |
|---|---|
| `impl AuteurContent` | « Voici ce qu'un contenu d'auteur sait faire » |
| `&self` | La fonction lit la fiche sans la modifier |
| `Check::new()` | Une feuille de contrôle, encore vide |
| `.text("nom", …)` | On contrôle ce champ |
| `.required()` | Il ne peut pas être vide |
| `.maximum(255)` | Il a 255 lettres au plus |
| `check.errors()` | La liste des problèmes. Vide, tout va bien |

Elle rend **toutes** les erreurs ensemble. La personne corrige sa fiche une fois, pas cinq.

Juste en dessous, `changes` compare deux versions d'une même fiche et rend le nom des champs différents. Le [journal de l'administration](/notions/administration/) s'en sert pour dire ce qui a changé.

## Ajouter une capacité au modèle

La bibliothèque range ses auteurs par siècle. Le siècle ne s'enregistre pas : il se **calcule** à partir de la date. Une valeur que l'on peut calculer n'a pas sa place dans la table, car elle finirait par contredire l'autre.

```rust modifier modules/catalogue/src/domain/auteur.rs
 impl AuteurContent {
+    /// Siècle de naissance : 1970 appartient au vingtième.
+    #[must_use]
+    pub fn siecle(&self) -> Option<u32> {
+        let date = self.naissance?.to_string();
+        let annee: u32 = date.get(..4)?.parse().ok()?;
+        Some(annee.div_ceil(100))
+    }
+
     /// Rend chaque champ incorrect avec son explication. Ajouter ici les règles du projet.
```

| Morceau | Ce qu'il veut dire |
|---|---|
| `Option<u32>` | Un siècle, ou rien si la date manque |
| `self.naissance?` | « Sans date, arrête-toi et rends `None` » |
| `.to_string()` | La date écrite `1970-03-08` |
| `date.get(..4)?` | Les quatre premières lettres, `1970` |
| `.parse().ok()?` | Ce texte devient un nombre |
| `annee.div_ceil(100)` | Divise par cent et arrondit au-dessus : 1970 donne 20, et 2000 donne 20 aussi |
| `#[must_use]` | Rust prévient si l'on calcule le siècle sans s'en servir |

Un modèle se teste en un instant, sans serveur ni base. Ajoutons les tests à la fin du fichier :

```rust modifier modules/catalogue/src/domain/auteur.rs
         ("naissance", Self::Naissance),
     ];
 }
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+
+    fn ne_en(date: &str) -> AuteurContent {
+        AuteurContent {
+            nom: "Exemple".to_owned(),
+            naissance: date.parse().ok(),
+        }
+    }
+
+    #[test]
+    fn donne_le_siecle() {
+        assert_eq!(ne_en("1970-03-08").siecle(), Some(20));
+        assert_eq!(ne_en("2000-12-31").siecle(), Some(20));
+        assert_eq!(ne_en("2001-01-01").siecle(), Some(21));
+        assert_eq!(ne_en("").siecle(), None);
+    }
+}
```

Les années 2000 et 2001 sont là exprès : c'est au bord que l'on se trompe.

```bash execute
cargo fmt --all
cargo test --quiet -p catalogue
```

```text attendu
test result: ok
```

Montrons le siècle sur la **fiche** d'un auteur, la page qui présente un seul élément. Le gabarit appelle la fonction du modèle, comme il lirait un champ :

```html modifier modules/catalogue/templates/auteur/fiche.html
       <div><dt>{{ frame.t("Naissance") }}</dt><dd>{{ frame.shown(item.content.naissance) }}</dd></div>
+      {% if let Some(siecle) = item.content.siecle() %}<div><dt>Siècle</dt><dd>{{ siecle }}</dd></div>{% endif %}
```

```schema
Une valeur calculée, de la table à l'écran
La table : garde seulement 1970-03-08
Le modèle : calcule 20 au moment voulu
La page : affiche 20, sans savoir comment
```

## Choisir les bons champs

```schema
Quatre questions avant d'ajouter un champ
Utile : quelqu'un le lira-t-il vraiment ?
Stable : sera-t-il encore vrai demain ?
Unique : est-il déjà écrit ailleurs ?
Permis : a-t-on le droit de le garder ?
```

| Idée | Problème | Mieux |
|---|---|---|
| `age` | Faux dans un an | `naissance` |
| `nom_de_l_auteur` dans un livre | Écrit deux fois, donc deux versions | Un lien vers `Auteur` |
| `telephone1`, `telephone2` | Et le troisième ? | Une autre entité, reliée |
| `religion` | Rien ne justifie de la garder | Ne pas la demander |

## L'erreur classique : le modèle calqué sur l'écran

L'écran montre « Aya Mba, 3 livres ». On ajoute donc un champ `nombre_de_livres`. Puis on supprime un livre, et l'on oublie de baisser le nombre. L'écran ment.

Le modèle décrit la réalité, pas une page. Le nombre de livres se compte au moment de l'afficher.

## Exercice : la fiche d'un emprunt

Un lecteur emprunte un livre pour trois semaines. Quels champs mettez-vous dans `Emprunt` ? Lesquels refusez-vous ?

<details>
<summary>Voir la solution</summary>

| Champ | Décision |
|---|---|
| `livre`, `lecteur` | Oui, deux liens |
| `sorti_le` | Oui, une date |
| `rendu_le` | Oui, facultative : vide veut dire « pas encore rendu » |
| `titre_du_livre` | Non, le livre le sait déjà |
| `en_retard` | Non, cela change chaque nuit. On le calcule |
| `a_rendre_le` | Cela se discute. Si la durée est toujours de trois semaines, on la calcule. Si une bibliothécaire peut la prolonger, on l'enregistre |

La dernière ligne n'a pas une seule bonne réponse. Un modèle suit les règles de **votre** métier.

</details>

```bash execute
fw check --only format,architecture,lint
git add --all
git commit --quiet --message "Calculer le siècle d'un auteur"
```

## À retenir

1. Un modèle garde ce qui compte. Une entité a un numéro.
2. `AuteurContent` est la fiche remplie, `Auteur` la fiche enregistrée.
3. Quatre structures pour quatre endroits : demande, métier, table, réponse.
4. Ce qui se calcule ne s'enregistre pas.
