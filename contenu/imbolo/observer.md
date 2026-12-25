+++
titre = "Observer et protéger son application"
resume = "Savoir que tout va bien, comprendre vite quand ça va mal, et fermer les portes que personne n'utilise."
minutes = 45
+++

## Le tableau de bord de la voiture

> **Dans la vie.** Vous ne démontez pas le moteur chaque matin. Un voyant vous prévient, une jauge vous informe, et le carnet d'entretien dit ce qui a été fait. Une application a besoin des trois.

| Dans la voiture | Dans l'application | Répond à |
|---|---|---|
| Voyant | Sonde `/health` | Est-ce que ça marche ? |
| Carnet | Journal | Que s'est-il passé ? |
| Jauge | Mesures | Combien, et à quelle vitesse ? |

## La sonde

```bash serveur
FW_METRICS_ADDRESS=127.0.0.1:9100 FW_LOG=info fw serve
```

```bash requete
curl -s -o /dev/null -w '%{http_code}\n' http://127.0.0.1:3000/health
```

```text attendu
200
```

Donnez cette adresse à un service de surveillance. Il l'ouvrira chaque minute et vous préviendra si elle ne répond plus. Vous l'apprendrez avant vos clients.

## Le journal

Le terminal de `fw serve` montre une ligne par demande : l'adresse, la réponse et la durée.

| `FW_LOG` | Montre |
|---|---|
| `error` | Seulement les pannes |
| `warn` | Ce qui est anormal |
| `info` | Chaque demande |
| `debug` | Beaucoup de détails, pour chercher un défaut |

Le journal ne contient ni mot de passe, ni cookie, ni ce qui suit le `?` d'une adresse. Gardez cette habitude dans vos propres lignes : un journal est souvent lu par plus de monde que la base.

Quand le code tombe en panne, la personne voit un message simple, et le détail va dans le journal. Une erreur trop bavarde aide surtout les curieux.

## Les mesures

```bash requete
curl -s http://127.0.0.1:3000/horaires > /dev/null
curl -s http://127.0.0.1:9100/metrics | grep 'count{route="/horaires"'
```

```text attendu
http_request_duration_seconds_count
```

Ces lignes sont faites pour un outil comme [Prometheus](https://prometheus.io), qui les relève et dessine des courbes. Trois questions suffisent pour commencer :

```schema
Trois jauges à regarder
Le débit : combien de demandes par seconde ?
Les erreurs : quelle part répond 500 ?
La durée : combien de temps attendent les plus lentes ?
```

Regardez les plus lentes, pas la moyenne. Si neuf personnes attendent 10 millisecondes et la dixième 5 secondes, la moyenne a l'air bonne, pas la dixième personne.

Ces courbes servent aussi à décider. Avant de compliquer l'application, elles disent si une partie en a vraiment besoin. C'est le sujet de la prochaine leçon.

Chaque programme demande sa propre adresse de mesures. Le jour où votre application en aura plusieurs, donnez-leur des ports différents.

Ne publiez jamais le port des mesures : il ne demande aucun mot de passe.

## Les protections déjà en place

Vous avez avancé pendant tout ce cours avec ces protections, sans les voir :

| Protection | Par défaut | Réglage |
|---|---|---|
| Taille d'une demande | 1 Mio | `FW_BODY_LIMIT` |
| Durée d'une demande | 30 secondes | `FW_TIMEOUT` |
| Demandes par personne | 50 par seconde | `FW_RATE_LIMIT` |
| Écriture venue d'un autre site | Refusée | `FW_TRUSTED_ORIGINS` |

Essayons la dernière. Un autre site tente d'envoyer un formulaire à votre place :

```bash requete
curl -s -o /dev/null -w '%{http_code}\n' http://127.0.0.1:3000/livraison \
  -H 'Origin: https://un-autre-site.example' -d 'montant=30'
```

```text attendu
403
```

> **Dans la vie.** Quelqu'un dépose à votre banque un ordre de virement déjà rempli à votre nom. La banque regarde d'où il vient avant de l'exécuter.

## L'erreur classique : tout le monde a la même adresse

Derrière un serveur frontal, toutes les demandes semblent venir de lui. La limite par personne devient alors une limite pour tous, et les visiteurs sont refusés à tort. Le déploiement fourni règle cela. Si vous installez votre propre serveur frontal, donnez son adresse dans `FW_TRUSTED_PROXIES`.

## Les pièces des autres

Votre application contient des centaines de bibliothèques écrites par d'autres. Une faille peut être découverte dans l'une d'elles, des mois après votre dernière ligne de code.

> **Dans la vie.** Un rappel de voitures : la vôtre roule bien, mais une pièce est dangereuse. Il faut savoir que vous l'avez, et la changer.

```bash
cargo install --locked cargo-deny
fw check --only audit
```

Cette commande compare vos bibliothèques à la liste des failles connues. Lancez-la chaque semaine, même si vous ne changez rien.

L'inventaire complet s'écrit ainsi. Il répond en une minute à la question « avons-nous cette pièce ? » :

```bash execute
fw sbom --output ../inventaire.json
```

```text attendu
composants écrits
```

## Quand rien ne marche

```bash
fw doctor
```

Il examine votre ordinateur et le projet, ne change rien, et propose une correction pour chaque problème trouvé.

## Exercice : enquête

Un client écrit : « le site est lent depuis ce matin ». Dans quel ordre cherchez-vous ?

<details>
<summary>Voir une réponse possible</summary>

1. La sonde : l'application répond-elle ?
2. Les mesures : est-ce lent pour toutes les adresses, ou pour une seule ? Depuis quelle heure exactement ?
3. Le journal, à cette heure-là : une erreur se répète-t-elle ?
4. Ce qui a changé ce matin : une mise à jour, beaucoup de visiteurs, une table devenue grande ?
5. Seulement alors, le code, avec la leçon [Mesurer et accélérer](/rust/mesurer-et-accelerer/).

On va du plus large au plus précis. Commencer par le code, c'est chercher ses clés sous le lampadaire parce qu'il y a de la lumière.

</details>

## À retenir

1. Une sonde prévient, un journal raconte, des mesures comparent.
2. Un secret ne va jamais dans le journal.
3. Les bibliothèques se vérifient régulièrement, même sans changement de votre code.
4. Chercher une panne, c'est aller du plus large au plus précis.
