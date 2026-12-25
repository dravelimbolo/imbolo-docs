Dans le `match`, `0..=3` et `4..=17` disent les limites sans calcul, et `_` prend tous les autres âges.

Dans la boucle, `economies` grandit à chaque tour : elle finira par atteindre le prix. Si rien n'est mis de côté, le but n'est jamais atteint et la boucle ne s'arrêterait pas. L'énoncé suppose donc une somme supérieure à zéro. La leçon sur les erreurs montrera comment refuser ce cas.
