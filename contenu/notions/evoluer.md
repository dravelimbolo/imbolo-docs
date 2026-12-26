+++
titre = "Évoluer et partager un module"
resume = "Changer l'architecture sans réécrire, revenir en arrière, et reprendre un module d'un autre projet."
minutes = 40
+++

## Agrandir sans déménager

> **Dans la vie.** La cuisine d'un restaurant ne suit plus. On peut l'agrandir, ou ouvrir un atelier en face. Avant de casser un mur, on regarde les plans. Et l'on garde un moyen de revenir.

Une architecture n'est pas un choix pour la vie. `fw evolve` la change, avec vos tests comme filet.

| Changement | Commande | Ce qui bouge |
|---|---|---|
| Séparer les contrats | `--to monolithe-modulaire` | Les imports |
| Ranger en hexagonal | `--to hexagonal` | Les dossiers et les imports |
| Permettre les événements | `--to evenementiel` | Une ligne de `fw.toml` |
| Sortir un module | `--to microservices --module <nom>` | Le branchement |
| Le faire rentrer | `--to monolithe-modulaire --module <nom>` | Le branchement |

```schema
Ce que fait --apply
Avant : vos tests sont lancés sur le code d'aujourd'hui
Changer : le travail est fait dans un dossier à part
Après : les mêmes tests sont lancés sur le résultat
Résultat : tout est vert, une branche Git vous attend. Sinon, rien n'a changé
```

Vos fonctions gardent leur contenu. C'est pour cela que l'on écrit des tests **avant** d'en avoir besoin.

## Faut-il sortir un module ?

Un **service** est un module avec son propre programme.

| Bonne raison | Mauvaise raison |
|---|---|
| Une partie reçoit cent fois plus de visites | C'est moderne |
| Une équipe veut livrer sans attendre l'autre | Le code est mal rangé |
| Une panne ici ne doit pas arrêter le reste | Un article en parlait |

Un code mal rangé, coupé en deux, donne deux codes mal rangés, avec un réseau au milieu.

## Lire le plan

```bash execute
fw evolve --to microservices --module prets --plan
```

```text attendu
prets
```

Le plan n'écrit rien. Lisez-y trois choses : les fichiers touchés, les appels qui passeront par le réseau, et les garanties perdues.

## L'essayer

```bash execute
fw evolve --to microservices --module prets --apply
git merge --quiet --ff-only evolution/prets-microservices
```

```bash serveur
fw serve
```

```bash requete
A=http://127.0.0.1:3000/api/v1
curl -s -b ../moi.txt $A/prets/prets?size=1
curl -sf -o /dev/null -b ../moi.txt $A/prets/prets -H 'Content-Type: application/json' \
  -d '{"livre":3,"lecteur":"Awa","courriel":"awa@example.org","retour":"2027-03-01","rendu":false}'
sleep 4
curl -s -b ../moi.txt $A/catalogue/livres/3
```

```text attendu
"lecteur":"Paul"
"disponible":false
```

Deux programmes tournent. Les adresses sont les mêmes, l'événement traverse le réseau, et le catalogue réagit toujours. Entre eux, chacun montre un certificat et tout est chiffré.

## Revenir en arrière

Un essai honnête a le droit de se terminer par « non » :

```bash execute
fw evolve rollback
```

L'évolution est annulée par un **nouveau** commit. L'histoire garde la trace de l'essai, et votre travail fait depuis reste là.

| | `fw evolve rollback` | `--to monolithe-modulaire --module` |
|---|---|---|
| Annule | La dernière évolution | N'importe quel service, même ancien |
| Données du service | À reprendre vous-même | L'application reçoit l'adresse de sa base |

## Une opération sur deux modules

Prêter un livre et débiter une carte, dans deux modules. Si le deuxième échoue, il faut défaire le premier. `Transactions`, demandé dans `build`, sert à cela :

```rust
let mut transaction = self.transactions.begin_shared("emprunter", &["cartes"]).await;
let cle = transaction.key("debit");
transaction.on_rollback({
    let (cartes, cle) = (Arc::clone(&self.cartes), cle.clone());
    move || {
        let (cartes, cle) = (Arc::clone(&cartes), cle.clone());
        async move { cartes.rembourser(cle).await }
    }
});
let resultat = self.debiter_puis_preter(cle).await;
transaction.finish(resultat).await
```

| Geste | Sens |
|---|---|
| `begin_shared(nom, modules)` | Ouvrir, en nommant les modules concernés |
| `key(etape)` | Un numéro unique, pour ne pas faire deux fois la même étape |
| `on_rollback(…)` | Dire comment défaire, **avant** de faire |
| `finish(resultat)` | Garder tout, ou tout défaire dans l'ordre inverse |

> **Dans la vie.** Pour un voyage, vous réservez le train puis l'hôtel. L'hôtel est complet ? Vous annulez le train. C'est une **saga**.

Dans un seul programme, personne d'autre ne passe au milieu. Entre deux services, si. `fw evolve` s'arrête alors et vous demande de l'accepter, avec `--decision emprunter=saga`. Le choix est écrit dans `fw.toml`.

Si l'effet peut arriver un peu plus tard, un [événement](/notions/evenements/) est plus simple et plus solide.

## Reprendre un module d'ailleurs

Une autre équipe a déjà écrit un module d'avis, dans son projet :

```bash execute
cd ..
fw new ailleurs --interface serveur --code hexagonal --deploiement evenementiel --no-input
cd ailleurs
fw generate resource Avis texte:text note:int --module avis --plural avis --public
git add --all
git commit --quiet --message "Recueillir des avis"
cd ../bibliotheque
```

Demandons-le :

```bash execute
fw add module ../ailleurs --module avis || true
```

```text attendu
ouvrent des adresses à tous
rien n'a été installé
```

Sans terminal, ou si vous répondez non, la commande montre tout et n'installe rien : les fichiers, les bibliothèques, la base. Elle signale aussi les fichiers qui ouvrent des adresses à tous, sans compte. Lisez, puis acceptez :

```bash execute
fw add module ../ailleurs --module avis --yes
fw migrate
```

| Source | Exemple |
|---|---|
| Un dossier | `fw add module ../ailleurs` |
| Un dépôt Git | `fw add module https://exemple.fr/avis.git --version v1.2.0` |

Le code devient le vôtre. Il ne se mettra pas à jour seul.

> **Dans la vie.** Accueillir un module, c'est donner une clé de la maison. Prenez-le chez quelqu'un que vous connaissez.

Ce module était **public** chez les autres. Il l'est donc maintenant chez vous : relisez toujours `READ`, `CREATE`, `UPDATE` et `DELETE` après une installation.

## Mettre à jour Imbolo

La version est écrite dans le `Cargo.toml` du projet. Avant de la changer, lisez le [journal des changements]({{imbolo}}/blob/main/CHANGELOG.md). Changez-la, puis :

```bash
fw generate wiring
fw check
```

Un code écrit à la main n'est jamais modifié. Si une fonction a changé de nom, Rust montre chaque endroit.

## L'erreur classique : évoluer pour réparer

« Le site est lent, passons aux microservices. » Un appel dans le même programme dure presque rien. Le même appel par le réseau dure mille fois plus. [Mesurez](/notions/observer/) d'abord : neuf fois sur dix, il manque un index.

## Exercice : que faites-vous ?

1. Deux équipes se gênent dans le même module.
2. Le module des images sature la machine. Les autres dorment.
3. Vous êtes seul, avec cent visiteurs par jour, et vous avez lu un article sur les microservices.

<details>
<summary>Voir la solution</summary>

1. Coupez le **module** en deux, dans le même programme. Cela suffit souvent.
2. Sortez ce module. C'est exactement le cas prévu.
3. Fermez l'article, et ajoutez la fonction que vos visiteurs demandent.

</details>

```bash execute
fw check --only format,architecture,lint
git add --all
git commit --quiet --message "Accueillir les avis"
```

## À retenir

1. `--plan` montre, `--apply` prépare une branche, `rollback` annule.
2. Les tests sont le filet : sans eux, pas d'évolution sûre.
3. Un service répond à un problème mesuré.
4. Un module repris est du code à relire.
