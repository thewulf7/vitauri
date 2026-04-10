import { Button, Text, View, invoke } from "./vitauri-runtime";

export function App() {
  return (
    <View style={{ background: "#16212c", padding: 24 }}>
      <View style={{ background: "#27384d", padding: 20, minHeight: 140 }}>
        <Text style={{ fontSize: "title" }}>Vitauri</Text>
        <Text>
          React-authored UI compiled into a native draw tree for the PS Vita shell.
        </Text>
      </View>

      <View style={{ background: "#1f2c38", padding: 18, minHeight: 96 }}>
        <Text>
          The frontend source of truth lives in TSX, while Rust owns rendering,
          lifecycle, input, and IPC.
        </Text>
      </View>

      <View style={{ background: "#1f2c38", padding: 18, minHeight: 96 }}>
        <Text>
          This is the Tauri-for-Vita model: React-style authoring without a
          webview.
        </Text>
      </View>

      <Button onPress={invoke("system:ping")}> 
        Run IPC ping
      </Button>

      <Button onPress={invoke("app:version")}>App version</Button>
    </View>
  );
}

export default App;
