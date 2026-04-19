use std::io;

fn main() -> io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        let mut res = winres::WindowsResource::new();
        // Here you can set an icon using res.set_icon("path/to/icon.ico");
        res.set("ProductName", "Bennerdo Browser");
        res.set("FileDescription", "Privacy-first lightweight browser");
        res.compile()?;
    }
    Ok(())
}
