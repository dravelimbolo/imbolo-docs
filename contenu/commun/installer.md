Imbolo n'est pas encore publié sur crates.io, le magasin de paquets de Rust. On l'installe donc depuis son code. Il faut [Rust](https://www.rust-lang.org/fr/tools/install) et [Git](https://git-scm.com/downloads) :

```bash installation
git clone {{imbolo}}
cd imbolo
git checkout {{revision}}
cargo install --path crates/imbolo --locked
cd ..
```

La troisième ligne choisit la version exacte utilisée par ces leçons. Git parle alors de « detached HEAD » : c'est normal. Gardez le dossier `imbolo`, car vos projets s'en servent.
