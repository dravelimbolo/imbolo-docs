//! Exercice de la leçon « Prêter sans donner : les références ».

#[cfg(not(feature = "solution"))]
mod enonce;
#[cfg(feature = "solution")]
mod solution;

#[cfg(not(feature = "solution"))]
pub use enonce::*;
#[cfg(feature = "solution")]
pub use solution::*;
