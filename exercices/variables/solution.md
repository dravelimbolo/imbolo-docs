Avec trois pains à 120 centimes, `total` vaut 360. Il reste 500 moins 360, soit 140 centimes.

`total` ne change jamais : `let` suffit, `mut` serait inutile. Si le billet est trop petit, `cargo run` et `cargo test` arrêtent le programme avec une erreur, car `u32` n'accepte pas de nombre négatif. Une leçon suivante montrera comment répondre proprement dans ce cas.
