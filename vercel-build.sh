#!/usr/bin/env bash
# Vercel's build command. The site lands in `public/`.
set -euo pipefail
export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH" # As in vercel-install.sh
"$(dirname "$0")/build.sh"
