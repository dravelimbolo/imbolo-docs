//! Exercice de la leçon « La propriété : à qui appartient cette valeur ? ».

#[cfg(not(feature = "solution"))]
mod enonce;
#[cfg(feature = "solution")]
mod solution;

#[cfg(not(feature = "solution"))]
pub use enonce::*;
#[cfg(feature = "solution")]
pub use solution::*;
