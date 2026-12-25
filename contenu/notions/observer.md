+++
titre = "Santé, journaux et mesures"
resume = "Apprendre un problème avant ses visiteurs, et savoir où chercher."
minutes = 25
+++

## Chez le médecin

> **Dans la vie.** Le médecin prend le pouls : le cœur bat-il ? Il lit le dossier : que s'est-il passé ? Il regarde la courbe de température : depuis quand, et combien ? Trois outils, trois questions.

| Outil | Question | Où |
|---|---|---|
| La sonde | Est-elle vivante ? | `/health` |
| Le journal | Que s'est-il passé ? | Le terminal |
| Les mesures | Combien, et à quelle vitesse ? | `/metrics`, sur un autre port |

```bash serveur
FW_METRICS_ADDRESS=127.0.0.1:9100 fw serve
```

## La sonde

```bash requete
curl -s -w ' %{http_code}\n' http://127.0.0.1:3000/health
```

```text attendu
ok 200
```

Un service de surveillance l'ouvre chaque minute et vous écrit si elle se tait. Docker s'en sert aussi pour savoir quand l'application est prête.

La sonde dit « le programme répond ». Elle ne dit pas « la base répond ». Surveillez donc aussi une vraie page.

## Le journal

Une ligne par demande : la méthode, l'adresse, la réponse, la durée.

| `FW_LOG` | Montre | Quand |
|---|---|---|
| `error` | Les pannes | |
| `warn` | Et ce qui est étrange | Beaucoup de visiteurs |
| `info` | Et chaque demande | Au départ |
| `debug` | Et les détails | Chercher un défaut, chez soi |
| `trace` | Tout | Rarement |

Le vôtre s'écrit avec `tracing` :

```rust
tracing::warn!(pret = pret.id, "retour refusé : déjà rendu");
```

| Morceau | Ce qu'il fait |
|---|---|
| `warn!` | Le niveau : « étrange, sans être une panne » |
| `pret = pret.id` | Une donnée rangée à part, que l'on peut chercher ensuite |
| Le texte | Une phrase fixe. Fixe, elle se compte : combien de fois cette semaine ? |

Notez **le numéro**, jamais la personne. Ni adresse, ni mot de passe, ni contenu d'un message. Un journal est lu, copié et gardé longtemps.

Imbolo applique la même règle : ce qui suit le `?` d'une adresse n'y figure pas, car un jeton pourrait s'y trouver.

## Quand le code échoue

```schema
Une erreur, deux publics
La personne : « Une erreur est survenue », sans détail
Le journal : la cause exacte, à cette heure-là
Vous : cherchez l'heure que la personne vous donne
```

Les erreurs `Internal` et `Unavailable` écrivent seules leur cause. Les autres, comme « introuvable », ne sont pas des pannes.

## Les mesures

```bash requete
curl -s -o /dev/null -b ../moi.txt http://127.0.0.1:3000/api/v1/catalogue/livres/1
curl -s http://127.0.0.1:9100/metrics | grep 'count{route="/api/v1/catalogue/livres/{id}"'
```

```text attendu
http_request_duration_seconds_count
```

L'adresse est notée `livres/{id}`, et non `livres/1`. Sinon, dix mille livres feraient dix mille courbes.

Un outil comme [Prometheus](https://prometheus.io) relève ces nombres et dessine. Trois courbes suffisent :

| Courbe | Demande à Prometheus |
|---|---|
| Demandes par seconde | `sum(rate(http_request_duration_seconds_count[5m]))` |
| Part des pannes | La même avec `{status=~"5.."}`, divisée par le total |
| Durée des plus lentes | `histogram_quantile(0.95, sum by (le, route) (rate(http_request_duration_seconds_bucket[5m])))` |

### Lire une demande à Prometheus

`sum(rate(http_request_duration_seconds_count[5m]))` se lit du milieu vers l'extérieur :

| Morceau | Sens |
|---|---|
| `http_request_duration_seconds_count` | Le compteur des demandes. Il ne fait que monter |
| `[5m]` | Regarde ses valeurs sur les cinq dernières minutes |
| `rate(…)` | De combien monte-t-il chaque seconde ? |
| `sum(…)` | Additionne toutes les adresses |

> **Dans la vie.** Un compteur de voiture donne les kilomètres depuis l'achat. Pour connaître la vitesse, on regarde de combien il avance en un moment. `rate` fait ce calcul.

« 95 % » veut dire : dix-neuf personnes sur vingt attendent moins que cela. La moyenne, elle, cache la vingtième.

Ne publiez jamais le port 9100. Il ne demande pas de mot de passe.

## Les pièces des autres

Votre application contient des centaines de bibliothèques. L'une d'elles peut avoir une faille découverte demain.

| Commande | Répond à |
|---|---|
| `fw check --only audit` | L'une d'elles est-elle dangereuse ? |
| `fw sbom` | Lesquelles avons-nous, et sous quelle licence ? Cette liste s'appelle un **SBOM** |

```bash execute
fw sbom --output ../inventaire.json
```

```text attendu
composants écrits
```

> **Dans la vie.** Un aliment est rappelé. Avec la liste de vos courses, vous savez en une minute si vous l'avez acheté.

## L'erreur classique : tout surveiller

Vingt alertes par jour, et plus personne ne les lit. N'alertez que si quelqu'un doit se lever : le site ne répond plus, les pannes dépassent 1 %, le disque est presque plein. Le reste se regarde le lundi.

## Exercice : par où commencer ?

« Le site est lent », écrit un lecteur. Vous avez les trois outils. Dans quel ordre ?

<details>
<summary>Voir la solution</summary>

1. La sonde : répond-elle, et en combien de temps ?
2. Les mesures : une seule adresse est lente, ou toutes ? Depuis quelle heure ?
3. Le journal à cette heure-là.
4. Ce qui a changé juste avant : mise à jour, table devenue grande, beaucoup de visiteurs.

Une seule adresse lente fait penser à une requête sans index. Toutes les adresses lentes font penser à la machine.

</details>

## À retenir

1. La sonde prévient, le journal raconte, les mesures comparent.
2. Un numéro dans le journal, jamais une personne.
3. Regardez les plus lents, pas la moyenne.
4. Une alerte doit mériter que l'on se lève.
