import { Button, Text, View } from "./vitauri-runtime";

export function App() {
  return View(
    { background: "#16212c", padding: 24 },
    View(
      { background: "#27384d", padding: 20, minHeight: 140 },
      Text("Vitauri"),
      Text("React-like UI, immediate-mode canvas renderer, native Vita shell.")
    ),
    View(
      { background: "#1f2c38", padding: 18, minHeight: 88 },
      Text("Commands bridge to Rust with a Tauri-style invoke model.")
    ),
    Button("Run IPC ping", "system:ping", {})
  );
}
