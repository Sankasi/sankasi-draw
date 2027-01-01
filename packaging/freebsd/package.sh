#!/bin/bash
# Stage the FreeBSD package. The aarch64 build has no DWG decoder, so its
# desktop entry drops the DWG MIME types.
set -euo pipefail
LINUX="$(cd "$(dirname "$0")/../linux" && pwd)"
APP_ID="sankasi-draw"
STAGE="${STAGE:-/var/tmp/stage}"
if [[ "$ARCH" = aarch64 ]]; then
    sed -e 's#image/vnd.dwg;##' \
        -e 's#image/x-dwg-standards;##' \
        -e 's#image/x-dwg-template;##' \
        "$LINUX/$APP_ID.desktop" >"$STAGE/share/applications/$APP_ID.desktop"
fi
