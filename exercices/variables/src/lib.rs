//! Exercice de la leçon « Ranger des valeurs : les variables ».

#[cfg(not(feature = "solution"))]
mod enonce;
#[cfg(feature = "solution")]
mod solution;

#[cfg(not(feature = "solution"))]
pub use enonce::rendre_monnaie;
#[cfg(feature = "solution")]
pub use solution::rendre_monnaie;
