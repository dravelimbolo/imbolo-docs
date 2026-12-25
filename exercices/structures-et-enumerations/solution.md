`frais` ouvre le cas `Domicile` et y trouve la distance. Les deux autres cas n'ont rien à transporter.

Dans `total`, `if let Some(bon)` veut dire : « s'il y a un bon, appelle-le `bon` et fais ceci ». Sans bon, le total ne change pas. `saturating_sub` évite l'arrêt brutal vu à la leçon sur les variables, quand un `u32` descend sous zéro.
