fn main() {
    #[cfg(windows)]
    {
        if std::path::Path::new("icons/icon.ico").exists() {
            let mut res = winresource::WindowsResource::new();
            res.set_icon("icons/icon.ico");
            res.set("ProductName", "Krono Control");
            res.set("FileDescription", "Krono Control");
            let _ = res.compile();
        }
    }
}
