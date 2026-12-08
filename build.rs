fn main() {
    #[cfg(windows)]
    {
        if std::path::Path::new("assets/icon.ico").exists() {
            let mut res = winresource::WindowsResource::new();
            res.set_icon("assets/icon.ico");
            res.set("ProductName", "Astro Fly");
            res.set("FileDescription", "Astro Fly - 3D Astrophotography Flythrough Generator");
            let _ = res.compile();
        }
    }
}
