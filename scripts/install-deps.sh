#!/usr/bin/env bash

set -euo pipefail

MODE="full"

for arg in "$@"; do
  case "$arg" in
    --host-only)
      MODE="host"
      ;;
    --help|-h)
      cat <<'EOF'
Usage: ./scripts/install-deps.sh [--host-only]

Installs the Rust tooling required for Vitauri.

Options:
  --host-only   Install only the host development dependencies.
  -h, --help    Show this help text.
EOF
      exit 0
      ;;
    *)
      printf 'Unknown argument: %s\n' "$arg" >&2
      exit 1
      ;;
  esac
done

have_cmd() {
  command -v "$1" >/dev/null 2>&1
}

die() {
  printf '%s\n' "$1" >&2
  exit 1
}

log() {
  printf '\n==> %s\n' "$1"
}

resolve_vitasdk_root() {
  if [[ -n "${VITASDK:-}" ]]; then
    export VITASDK
  else
    export VITASDK="$HOME/.local/vitasdk"
  fi

  export PATH="$VITASDK/bin:$PATH"
}

ensure_macos_prereqs() {
  if have_cmd brew; then
    local packages=()

    brew list wget >/dev/null 2>&1 || packages+=(wget)
    brew list cmake >/dev/null 2>&1 || packages+=(cmake)

    if (( ${#packages[@]} > 0 )); then
      log "Installing VitaSDK prerequisites with Homebrew"
      brew install "${packages[@]}"
    fi

    return 0
  fi

  if have_cmd port; then
    log "Installing VitaSDK prerequisites with MacPorts"
    sudo port install wget cmake
    return 0
  fi

  die "VitaSDK installation on macOS requires Homebrew or MacPorts. Install one of them first, then rerun this script."
}

ensure_linux_prereqs() {
  if have_cmd apt-get; then
    log "Installing VitaSDK prerequisites with apt"
    sudo apt-get update
    sudo apt-get install -y make git cmake python3 wget patch
    return 0
  fi

  if have_cmd dnf; then
    log "Installing VitaSDK prerequisites with dnf"
    sudo dnf install -y make git cmake python3 wget patch
    return 0
  fi

  if have_cmd pacman; then
    log "Installing VitaSDK prerequisites with pacman"
    sudo pacman -Sy --needed make git cmake python wget patch
    return 0
  fi

  die "Unsupported Linux package manager for automatic VitaSDK prerequisite installation. Install make, git, cmake, python3, wget, and patch manually, then rerun this script."
}

ensure_vitasdk_prereqs() {
  local missing=()
  local tool

  for tool in git make patch cmake wget; do
    if ! have_cmd "$tool"; then
      missing+=("$tool")
    fi
  done

  if (( ${#missing[@]} == 0 )); then
    return 0
  fi

  if [[ "$(uname -s)" == "Darwin" ]]; then
    for tool in git make patch; do
      if ! have_cmd "$tool"; then
      die "Missing required developer tools: ${missing[*]}. Install Xcode Command Line Tools, then rerun this script."
      fi
    done
  fi

  case "$(uname -s)" in
    Darwin)
      ensure_macos_prereqs
      ;;
    Linux)
      ensure_linux_prereqs
      ;;
    *)
      die "Automatic VitaSDK installation is only supported by this script on macOS and Linux."
      ;;
  esac

  for tool in git make patch cmake wget; do
    if ! have_cmd "$tool"; then
      die "Failed to install required VitaSDK prerequisite: $tool"
    fi
  done
}

install_rustup() {
  if have_cmd rustup && have_cmd cargo; then
    return 0
  fi

  log "Installing Rust toolchain via rustup"
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y

  export PATH="$HOME/.cargo/bin:$PATH"

  if ! have_cmd rustup || ! have_cmd cargo; then
    printf 'Rust installation completed, but rustup/cargo are still unavailable in PATH. Restart your shell and rerun this script.\n' >&2
    exit 1
  fi
}

ensure_nightly_toolchain() {
  if rustup toolchain list | grep -q '^nightly'; then
    log "Nightly toolchain already installed"
  else
    log "Installing nightly Rust toolchain"
    rustup toolchain install nightly
  fi

  if rustup component list --toolchain nightly | grep -q '^rust-src .*installed'; then
    log "nightly rust-src already installed"
    return 0
  fi

  log "Installing nightly rust-src"
  rustup component add rust-src --toolchain nightly
}

ensure_frontend_toolchain() {
  if ! have_cmd npm; then
    die "Node.js/npm is required to compile the TSX frontend into native UI IR. Install Node.js and rerun this script."
  fi

  log "Installing frontend build dependencies"
  npm ci --prefix frontend
}

ensure_cargo_vita() {
  if cargo vita --help >/dev/null 2>&1; then
    log "cargo-vita already installed"
    return 0
  fi

  log "Installing cargo-vita"
  cargo +nightly install cargo-vita
}

ensure_vitasdk() {
  resolve_vitasdk_root

  if [[ -x "$VITASDK/bin/arm-vita-eabi-gcc" ]]; then
    log "Using VitaSDK at $VITASDK"
    return 0
  fi

  if [[ -e "$VITASDK" ]]; then
    die "VITASDK path already exists but does not look like a complete install: $VITASDK. Remove it or set VITASDK to a different path and rerun this script."
  fi

  ensure_vitasdk_prereqs

  local temp_dir
  temp_dir="$(mktemp -d)"

  log "Cloning vdpm"
  git clone --depth 1 https://github.com/vitasdk/vdpm "$temp_dir/vdpm"

  log "Installing VitaSDK into $VITASDK"
  (
    cd "$temp_dir/vdpm"
    ./bootstrap-vitasdk.sh
    ./install-all.sh
  )

  rm -rf "$temp_dir"

  if [[ ! -x "$VITASDK/bin/arm-vita-eabi-gcc" ]]; then
    die "VitaSDK installation finished without creating arm-vita-eabi-gcc under $VITASDK/bin."
  fi

  cat <<EOF

VitaSDK is installed for this shell session.

Persist it in your shell profile before running Vita builds in a new terminal:

  export VITASDK="$VITASDK"
  export PATH="$VITASDK/bin:$PATH"

EOF

  cat <<'EOF'

For upload and run-from-host workflows, install vitacompanion on the Vita and set:

  export VITA_IP="your-vita-ip"

Then you can use:

  cargo vita-upload
  cargo vita-update-run

EOF
}

log "Bootstrapping Vitauri dependencies"
install_rustup

log "Updating stable toolchain"
rustup update stable

ensure_nightly_toolchain
ensure_frontend_toolchain

if [[ "$MODE" == "host" ]]; then
  log "Host-only setup complete"
  cargo --version
  exit 0
fi

ensure_cargo_vita
ensure_vitasdk

log "Dependency setup complete"
cargo --version
rustup toolchain list | grep '^nightly' || true
