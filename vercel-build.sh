#!/usr/bin/env bash
# Vercel's build command. The site lands in `public/`.
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
"$(dirname "$0")/build.sh"
