//! Exercice de la leçon « Tester son code ».

#[cfg(not(feature = "solution"))]
mod enonce;
pub mod panier;

#[cfg(feature = "solution")]
mod solution;

#[cfg(not(feature = "solution"))]
pub use enonce::*;
#[cfg(feature = "solution")]
pub use solution::*;
