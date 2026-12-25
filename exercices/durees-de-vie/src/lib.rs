//! Exercice de la leçon « Durées de vie ».

#[cfg(not(feature = "solution"))]
mod enonce;
#[cfg(feature = "solution")]
mod solution;

#[cfg(not(feature = "solution"))]
pub use enonce::*;
#[cfg(feature = "solution")]
pub use solution::*;
