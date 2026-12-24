//! As migrations vão embutidas no executável. Sem este aviso, o Cargo não recompila quando só um
//! `.sql` muda, e `api migrate` diria que terminou sem aplicar a migration nova.

fn main() {
    println!("cargo:rerun-if-changed=../../database/migrations");
}
