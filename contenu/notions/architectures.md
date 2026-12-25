+++
titre = "Architectures, modules et contrats"
resume = "Comprendre les grands mots, choisir sans se tromper, et savoir que rien n'est définitif."
minutes = 25
+++

## Deux questions différentes

On mélange souvent tout sous le mot « architecture ». Imbolo sépare deux questions :

| Question | Réponses possibles |
|---|---|
| Comment ranger le code **dans** un module ? | N-tiers, hexagonal |
| Combien de programmes, et comment se parlent-ils ? | Monolithe, monolithe modulaire, événementiel, microservices |

> **Dans la vie.** Ranger sa cuisine est une question. Vivre à cinq dans une maison ou dans cinq appartements en est une autre.

## Ranger le code d'un module

| | N-tiers | Hexagonal |
|---|---|---|
| Idée | Des étages : chacun parle à celui d'en dessous | Le métier au centre, le reste autour |
| Règles | `models` | `domain` |
| Actions | `services` | `application` |
| Adresses | `controllers` | `adapters/http` |
| Base | `repositories` | `adapters/persistence` |
| Convient à | Prototype, saisie simple, petite équipe | Règles nombreuses, projet qui dure |

L'API et les pages sont identiques dans les deux cas. En hexagonal, le métier ne connaît pas la base : il demande « un endroit où ranger des auteurs ». Cette demande s'appelle un **port**. Le code qui y répond avec une vraie base s'appelle un **adaptateur**.

> **Dans la vie.** Une prise murale est un port. La lampe et le chargeur s'y branchent sans que le mur sache lequel est là.

## Découper en programmes

```schema
Du plus simple au plus découpé
Monolithe : un programme, tout ensemble
Monolithe modulaire : un programme, des pièces séparées par des portes
Événementiel : les pièces s'annoncent ce qui arrive
Microservices : chaque pièce devient un programme
```

| Déploiement | Avantage | Prix à payer |
|---|---|---|
| Monolithe | Le plus simple à lancer | Tout finit par dépendre de tout |
| Monolithe modulaire | Simple à lancer et bien rangé | Il faut écrire des contrats |
| Événementiel | Un module lent ne bloque pas les autres | L'information arrive un peu après |
| Microservices | Chaque équipe avance seule | Réseau, pannes partielles, surveillance |

Le choix conseillé est le deuxième. `fw` n'accepte pas de commencer en microservices : on découpe quand un vrai besoin apparaît, avec des mesures pour le prouver.

`fw explain` compare tout cela dans le terminal :

```bash execute
fw explain hexagonal
fw explain monolithe-modulaire
```

```text attendu
hexagonal
monolithe-modulaire
```

`fw new` peut aussi choisir pour vous à partir de trois réponses :

| Option | Réponses |
|---|---|
| `--equipe` | `seul`, `petite`, `grande` |
| `--complexite` | `simple`, `moyenne`, `riche` |
| `--charge` | `faible`, `moderee`, `forte` |

## Un module, un sujet

Un bon module se résume en deux mots sans « et » : « le catalogue », « les prêts ». Il a ses propres tables. **Personne d'autre ne les lit.**

> **Dans la vie.** Votre voisin ne se sert pas dans votre frigo. Il sonne et il demande.

## Le contrat, la sonnette

Quand le module `prets` a besoin d'un titre, il ne lit pas la table des livres. Il appelle un **contrat** : une courte liste de questions auxquelles `catalogue` accepte de répondre.

```rust
#[async_trait]
pub trait Catalogue: Send + Sync {
    /// Titre d'un livre, s'il existe.
    async fn titre(&self, livre: i64) -> Result<Option<String>>;
}
```

### Lire ce contrat

| Morceau | Ce qu'il dit |
|---|---|
| `pub trait Catalogue` | Une liste de questions, sans les réponses. Un **trait** est une promesse |
| `: Send + Sync` | La réponse peut être préparée par plusieurs fils de travail à la fois |
| `#[async_trait]` | Permet d'écrire des questions qui prennent du temps |
| `async fn titre` | Une question. Il faudra attendre la réponse avec `.await` |
| `&self` | Celui qui répond. On ne sait pas qui c'est, et c'est voulu |
| `livre: i64` | Ce que l'on donne : un numéro de livre |
| `Result<…>` | La question peut échouer, par exemple si la base est arrêtée |
| `Option<String>` | Et le livre peut ne pas exister : `None` |

Les deux derniers se ressemblent, mais ils ne disent pas la même chose. `Ok(None)` veut dire « j'ai cherché, il n'y en a pas ». `Err(…)` veut dire « je n'ai pas pu chercher ».

Le contrat ne montre ni table, ni requête, ni structure interne. C'est ce qui permet de tout changer derrière lui.

| Sans contrat | Avec un contrat |
|---|---|
| Changer une table casse d'autres modules | La table change, la réponse reste |
| On ne sait plus qui dépend de qui | `depend_de` le dit dans `fw.toml` |
| Séparer un module demande de tout réécrire | `fw evolve` remplace l'appel par un appel réseau |

La leçon [Modules et contrats](/imbolo/contrats/) en écrit un complet.

## L'erreur classique : le raccourci

« Juste une petite lecture directe, on verra plus tard. » `fw check` la voit et la refuse. Essayons : le métier ne doit pas connaître la base.

```bash execute
cp modules/catalogue/src/domain/auteur.rs ../auteur.rs
echo 'use imbolo_data::sea_orm::DatabaseConnection as _;' >> modules/catalogue/src/domain/auteur.rs
fw check --only architecture > ../refus.txt 2>&1 && exit 1 || cat ../refus.txt
cp ../auteur.rs modules/catalogue/src/domain/auteur.rs
```

```text attendu
modules/catalogue/src/domain/auteur.rs
```

Le message nomme le fichier et la règle. Le raccourci est arrêté le jour où il est pris, pas deux ans plus tard.

## Rien n'est définitif

| Je veux passer | Commande |
|---|---|
| Du monolithe au modulaire | `fw evolve --to monolithe-modulaire` |
| Du N-tiers à l'hexagonal | `fw evolve --to hexagonal` |
| Un module en service | `fw evolve --module <nom> --to microservices` |

Ajoutez `--plan` pour voir ce qui changerait sans rien modifier, ou `--apply` pour le faire. La leçon [Sortir un module en service](/imbolo/evoluer/) les joue pour de vrai.

## Exercice : conseiller trois personnes

1. Une étudiante seule, une petite liste de lectures à rendre lundi.
2. Une équipe de quatre, un logiciel de gestion prévu pour dix ans.
3. Une équipe de trois qui veut des microservices « parce que tout le monde en fait ».

<details>
<summary>Voir la solution</summary>

1. N-tiers et monolithe : peu de règles, un seul programme.
2. Hexagonal et monolithe modulaire : les règles vont s'accumuler, et le rangement les protège.
3. Monolithe modulaire aussi. Les portes entre modules sont déjà là. Si un module a un jour besoin de vivre seul, `fw evolve` le sort.

</details>

## À retenir

1. Le rangement du code et le nombre de programmes sont deux choix séparés.
2. Un module possède ses tables, un contrat est sa sonnette.
3. Commencer simple n'enferme pas : `fw evolve` fait la suite.
