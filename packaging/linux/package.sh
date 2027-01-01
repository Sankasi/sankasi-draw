#!/bin/bash
# Stage the Linux package. The thumbnailer entry is installed where file managers look for it.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
APP_ID="sankasi-draw"
STAGE="${STAGE:-/var/tmp/stage}"
mkdir -p "$STAGE/usr/share/thumbnailers"
install -Dm644 "$HERE/$APP_ID.thumbnailer" "$STAGE/usr/share/thumbnailers/$APP_ID.thumbnailer"
