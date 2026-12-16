#!/bin/sh
set -eu

REPO="Joydeep2005Banik/Purru"
BIN_DIR="${PURRU_BIN_DIR:-$HOME/.local/bin}"
DATA_DIR="${XDG_DATA_HOME:-$HOME/.local/share}"
APP_DIR="$DATA_DIR/applications"
ICON_DIR="$DATA_DIR/icons/hicolor"

VERSION="latest"
UNINSTALL=0

while [ "$#" -gt 0 ]; do
    case "$1" in
        --uninstall)
            UNINSTALL=1
            shift
            ;;
        --version)
            VERSION="${2:?missing version argument}"
            shift 2
            ;;
        -h|--help)
            echo "Usage: install.sh [--version vX.Y.Z] [--uninstall]"
            exit 0
            ;;
        *)
            echo "Unknown option: $1" >&2
            exit 1
            ;;
    esac
done

if [ "$UNINSTALL" -eq 1 ]; then
    rm -f "$BIN_DIR/purru" "$APP_DIR/purru.desktop" \
        "$ICON_DIR/64x64/apps/purru.png" \
        "$ICON_DIR/128x128/apps/purru.png" \
        "$ICON_DIR/256x256/apps/purru.png"
    echo "Uninstalled Purru from $BIN_DIR and $DATA_DIR."
    exit 0
fi

ARCH="$(uname -m)"
if [ "$ARCH" != "x86_64" ]; then
    echo "Unsupported architecture: $ARCH (currently x86_64 Linux is supported)." >&2
    exit 1
fi

download_file() {
    if command -v curl >/dev/null 2>&1; then
        curl -fsSL "$1" -o "$2"
    elif command -v wget >/dev/null 2>&1; then
        wget -qO "$2" "$1"
    else
        echo "Error: curl or wget is required." >&2
        exit 1
    fi
}

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

TARBALL="$TMP_DIR/purru-linux-x86_64.tar.gz"
if [ -n "${PURRU_LOCAL_TARBALL:-}" ]; then
    cp "$PURRU_LOCAL_TARBALL" "$TARBALL"
else
    if [ "$VERSION" = "latest" ]; then
        BASE_URL="https://github.com/$REPO/releases/latest/download"
    else
        BASE_URL="https://github.com/$REPO/releases/download/$VERSION"
    fi
    URL="$BASE_URL/purru-linux-x86_64.tar.gz"
    SUMS_URL="$BASE_URL/SHA256SUMS.txt"
    SUMS_FILE="$TMP_DIR/SHA256SUMS.txt"

    echo "Downloading Purru from $URL ..."
    download_file "$URL" "$TARBALL"
    download_file "$SUMS_URL" "$SUMS_FILE"

    EXPECTED_LINE="$(grep -E '^[0-9a-fA-F]{64}[[:space:]]+\*?purru-linux-x86_64\.tar\.gz$' "$SUMS_FILE" | head -n 1 || true)"
    if [ -z "$EXPECTED_LINE" ]; then
        echo "Error: checksum for purru-linux-x86_64.tar.gz not found in SHA256SUMS.txt." >&2
        exit 1
    fi
    printf '%s\n' "$EXPECTED_LINE" > "$TMP_DIR/purru.sha256"

    echo "Verifying SHA-256 checksum..."
    if command -v sha256sum >/dev/null 2>&1; then
        (cd "$TMP_DIR" && sha256sum -c purru.sha256)
    elif command -v shasum >/dev/null 2>&1; then
        (cd "$TMP_DIR" && shasum -a 256 -c purru.sha256)
    else
        echo "Error: sha256sum (or shasum) is required to verify download integrity." >&2
        exit 1
    fi
fi

tar -xzf "$TARBALL" -C "$TMP_DIR"
SRC="$TMP_DIR/purru-linux-x86_64"

mkdir -p "$BIN_DIR" "$APP_DIR" \
    "$ICON_DIR/64x64/apps" \
    "$ICON_DIR/128x128/apps" \
    "$ICON_DIR/256x256/apps"

awk -v bin="$BIN_DIR/purru" '
    $0 == "Exec=purru" {
        if (index(bin, " ") > 0) {
            printf "Exec=\"%s\"\n", bin
        } else {
            printf "Exec=%s\n", bin
        }
        next
    }
    { print }
' "$SRC/purru.desktop" > "$TMP_DIR/purru.desktop"

install -m755 "$SRC/purru" "$BIN_DIR/purru"
install -m644 "$TMP_DIR/purru.desktop" "$APP_DIR/purru.desktop"
install -m644 "$SRC/icons/purru_64.png" "$ICON_DIR/64x64/apps/purru.png"
install -m644 "$SRC/icons/purru_128.png" "$ICON_DIR/128x128/apps/purru.png"
install -m644 "$SRC/icons/purru_256.png" "$ICON_DIR/256x256/apps/purru.png"

if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$APP_DIR" >/dev/null 2>&1 || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -f -t "$ICON_DIR" >/dev/null 2>&1 || true
fi

echo "Purru installed to $BIN_DIR/purru"
case ":$PATH:" in
    *":$BIN_DIR:"*)
        echo "Run 'purru' in your terminal or launch 'Purru' from your desktop app menu."
        ;;
    *)
        echo "Note: $BIN_DIR is not currently in your PATH."
        echo "Run \"$BIN_DIR/purru\" now, launch 'Purru' from your desktop app menu, or add $BIN_DIR to PATH:"
        echo "  export PATH=\"$BIN_DIR:\$PATH\""
        ;;
esac

