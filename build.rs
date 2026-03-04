// build.rs
fn main() {
  // Only run on Windows
  if cfg!(target_os = "windows") {
      let mut res = winres::WindowsResource::new();
      // Set an icon (make sure "icon.ico" exists in your project directory)
      res.set_icon("./icon.ico");
      // Optionally, set some version information
      res.set("FileDescription", "Corked Fork!");
      res.set("OriginalFilename", "corked_fork.cpl");
      res.set("ProductName", "Corked Fork CPL Applet");
      // Compile and embed the resource into your binary
      res.compile().unwrap();
  }
}
