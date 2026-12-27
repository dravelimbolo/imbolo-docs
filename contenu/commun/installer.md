Imbolo se trouve sur [crates.io](https://crates.io/crates/imbolo), le magasin de paquets de Rust. Comme une application sur un téléphone, il s'installe avec une seule commande. Il faut seulement [Rust](https://www.rust-lang.org/fr/tools/install), en version 1.100 ou plus récente :

```bash installation
cargo install imbolo --version {{version}} --locked
```

| Morceau | Rôle |
|---|---|
| `cargo install imbolo` | Télécharge Imbolo, le construit, puis ajoute la commande `fw` à votre ordinateur |
| `--version {{version}}` | Prend la version utilisée par ces leçons, pour obtenir les mêmes résultats |
| `--locked` | Prend exactement les pièces avec lesquelles Imbolo a été testé |

L'installation demande quelques minutes, une seule fois : votre ordinateur construit la commande lui-même. Si Rust est trop ancien, lancez `rustup update`, puis recommencez.
