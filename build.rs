// Icône Windows de Rusty Mockup, construite depuis les PNG du logo de la charte
// (rusty_kit : exemple render_icons). Chaque taille est dessinée nativement, sans
// redimensionnement, pour rester nette.
fn main() {
    #[cfg(target_os = "windows")]
    {
        let ico_path = "assets/img/icon.ico";
        let mut icon_dir = ico::IconDir::new(ico::ResourceType::Icon);
        for size in [256u32, 64, 48, 32, 24, 16] {
            let path = format!("assets/img/logo-app-{size}.png");
            println!("cargo:rerun-if-changed={path}");
            let img = image::open(&path).unwrap_or_else(|e| panic!("{path} : {e}")).to_rgba8();
            let icon = ico::IconImage::from_rgba_data(size, size, img.into_raw());
            icon_dir.add_entry(ico::IconDirEntry::encode(&icon).expect("encodage ICO"));
        }
        let mut file = std::fs::File::create(ico_path).expect("création de icon.ico");
        icon_dir.write(&mut file).expect("écriture de icon.ico");
        // Icônes de document (fichiers .rmock et .rmstyle), distinctes de celle de l'exe :
        // ressources 2 et 3, désignées par l'inscription dans l'explorateur (`exe,-2`).
        for p in ["assets/doc/doc-rmock.ico", "assets/doc/doc-rmstyle.ico"] {
            println!("cargo:rerun-if-changed={p}");
        }
        winresource::WindowsResource::new()
            .set_icon(ico_path)
            .set_icon_with_id("assets/doc/doc-rmock.ico", "2")
            .set_icon_with_id("assets/doc/doc-rmstyle.ico", "3")
            .compile()
            .expect("ressources Windows");
    }
}
