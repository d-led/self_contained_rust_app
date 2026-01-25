use std::path::Path;

fn main() {
    let dist_dir = Path::new("frontend/dist");

    if dist_dir.exists() {
        return;
    }

    std::fs::create_dir_all(dist_dir).expect("create frontend/dist");

    // Keep the backend buildable even before the frontend is built.
    // Docker builds overwrite this placeholder with the real Vite output.
    let placeholder = r#"<!doctype html>
<html lang="en">
  <head>
    <meta charset="UTF-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <title>Frontend not built</title>
    <style>
      body { font-family: system-ui, -apple-system, Segoe UI, Roboto, Helvetica, Arial; padding: 24px; }
      code { background: #f3f4f6; padding: 2px 6px; border-radius: 6px; }
    </style>
  </head>
  <body>
    <h1>Frontend not built yet</h1>
    <p>Run <code>cd frontend && npm install && npm run build</code>, then rebuild the backend.</p>
  </body>
</html>
"#;

    std::fs::write(dist_dir.join("index.html"), placeholder).expect("write placeholder index.html");
}

