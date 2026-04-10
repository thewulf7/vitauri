import { build } from "esbuild";
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { tmpdir } from "node:os";
import { fileURLToPath, pathToFileURL } from "node:url";

const REACT_ELEMENT = Symbol.for("react.element");
const REACT_FRAGMENT = Symbol.for("react.fragment");
const VALID_FONT_SIZES = new Set(["caption", "body", "title"]);

const scriptDir = dirname(fileURLToPath(import.meta.url));
const appEntrypoint = resolve(scriptDir, "../static/frontend/app.tsx");
const args = process.argv.slice(2);
const outIndex = args.indexOf("--out");

if (outIndex === -1 || !args[outIndex + 1]) {
  throw new Error("Usage: node compile.mjs --out <output-file>");
}

const outputPath = resolve(args[outIndex + 1]);
const tempDir = await mkdtemp(join(tmpdir(), "vitauri-frontend-"));
const bundlePath = join(tempDir, "app.bundle.mjs");

try {
  await build({
    absWorkingDir: scriptDir,
    bundle: true,
    entryPoints: [appEntrypoint],
    format: "esm",
    jsx: "automatic",
    jsxImportSource: "react",
    logLevel: "silent",
    nodePaths: [join(scriptDir, "node_modules")],
    outfile: bundlePath,
    platform: "node",
    target: ["node18"],
  });

  const frontendModule = await import(`${pathToFileURL(bundlePath).href}?t=${Date.now()}`);
  const App = frontendModule.default ?? frontendModule.App;

  if (typeof App !== "function") {
    throw new Error("app.tsx must export an App component or default component");
  }

  const root = normalizeRoot(App({}));
  await writeFile(outputPath, `${JSON.stringify(root, null, 2)}\n`);
} finally {
  await rm(tempDir, { force: true, recursive: true });
}

function normalizeRoot(rendered) {
  const nodes = normalizeChildren(rendered, defaultStyle());

  if (nodes.length !== 1) {
    throw new Error(`App must render exactly one root node; received ${nodes.length}`);
  }

  return nodes[0];
}

function normalizeChildren(value, inheritedStyle) {
  if (Array.isArray(value)) {
    return value.flatMap((item) => normalizeChildren(item, inheritedStyle));
  }

  if (value == null || typeof value === "boolean") {
    return [];
  }

  if (typeof value === "string" || typeof value === "number") {
    return [createTextNode(String(value), inheritedStyle)];
  }

  if (!isReactElement(value)) {
    throw new Error(`Unsupported child value: ${JSON.stringify(value)}`);
  }

  if (typeof value.type === "function") {
    return normalizeChildren(value.type(value.props ?? {}), inheritedStyle);
  }

  if (value.type === REACT_FRAGMENT) {
    return normalizeChildren(value.props?.children, inheritedStyle);
  }

  switch (value.type) {
    case "View":
      return [createViewNode(value.props ?? {}, inheritedStyle)];
    case "Text":
      return [createTextNode(readTextContent(value.props?.children), mergeStyle(inheritedStyle, value.props?.style, "text"))];
    case "Button":
      return [createButtonNode(value.props ?? {}, inheritedStyle)];
    default:
      throw new Error(`Unsupported host element: ${String(value.type)}`);
  }
}

function createViewNode(props, inheritedStyle) {
  const style = mergeStyle(inheritedStyle, props.style, "view");
  return {
    type: "view",
    style,
    children: normalizeChildren(props.children, style),
  };
}

function createTextNode(value, inheritedStyle) {
  return {
    type: "text",
    value,
    style: mergeStyle(inheritedStyle, undefined, "text"),
    children: [],
  };
}

function createButtonNode(props, inheritedStyle) {
  const style = mergeStyle(inheritedStyle, props.style, "button");
  const action = normalizeButtonAction(props);

  return {
    type: "button",
    label: props.label ?? readTextContent(props.children),
    command: action.command,
    payload: JSON.stringify(action.payload),
    style,
    children: [],
  };
}

function normalizeButtonAction(props) {
  if (typeof props.command === "string" && props.command.length > 0) {
    return {
      command: props.command,
      payload: props.payload ?? {},
    };
  }

  const action = props.onPress;

  if (action?.__vitauriAction === "invoke" && typeof action.command === "string") {
    return {
      command: action.command,
      payload: action.payload ?? {},
    };
  }

  throw new Error(
    "Button components require either command/payload props or onPress={invoke(...)}"
  );
}

function mergeStyle(parentStyle, patch, kind) {
  const next = { ...parentStyle };

  if (patch?.background != null) {
    next.background = patch.background;
  }

  if (patch?.foreground != null) {
    next.foreground = patch.foreground;
  }

  if (patch?.padding != null) {
    next.padding = patch.padding;
  }

  if (patch?.minHeight != null) {
    next.minHeight = patch.minHeight;
  } else if (kind !== "view") {
    next.minHeight = 0;
  }

  if (patch?.fontSize != null) {
    if (!VALID_FONT_SIZES.has(patch.fontSize)) {
      throw new Error(`Unsupported fontSize value: ${patch.fontSize}`);
    }

    next.fontSize = patch.fontSize;
  }

  return next;
}

function readTextContent(children) {
  const values = collectText(children).filter(Boolean);

  if (values.length === 0) {
    throw new Error("Text-like components require string children");
  }

  return values.join("");
}

function collectText(value) {
  if (Array.isArray(value)) {
    return value.flatMap(collectText);
  }

  if (value == null || typeof value === "boolean") {
    return [];
  }

  if (typeof value === "string" || typeof value === "number") {
    return [String(value)];
  }

  if (isReactElement(value) && value.type === REACT_FRAGMENT) {
    return collectText(value.props?.children);
  }

  throw new Error("Text content must be plain strings, numbers, or fragments");
}

function defaultStyle() {
  return {
    background: "#000000",
    foreground: "#f2f4f7",
    padding: 0,
    minHeight: 0,
    fontSize: "body",
  };
}

function isReactElement(value) {
  return typeof value === "object" && value !== null && value.$$typeof === REACT_ELEMENT;
}