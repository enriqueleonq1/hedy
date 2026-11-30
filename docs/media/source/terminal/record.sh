#!/bin/sh
# Records the terminal scene of the intro video: a real `hedy do` and
# `hedy task accept`, in English or Spanish, on a throwaway repo, with a
# scripted API-key agent (fake_model.py) instead of a real model, so it costs
# nothing and plays the same every time. Writes ../scene/terminal.js
# (../scene/terminal-es.js in Spanish).
#
#   sh terminal/record.sh [en|es]    (from docs/media/source; builds hedy first)
#
# Everything lives in a temporary folder with its own HEDY_DATA_DIR. The fake
# account's key ("sk-good") goes to the system keyring while it runs and is
# removed with the account at the end (its project moves to a spare account).
set -eu
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../../../.." && pwd)
cargo build -q -p hedy-cli --manifest-path "$repo/Cargo.toml"
hedy="$repo/target/debug/hedy"
work=$(mktemp -d)
port=18790
lang=${1:-en}
if [ "$lang" = es ]; then
  locale=es_ES.UTF-8 request="Agrega códigos de descuento al carrito" out=terminal-es.js
  approve=aprobar edit="quiere editar" run="quiere ejecutar" all="todo en esta tarea" yes=s quit=salir cancel=cancelar
else
  locale=en_US.UTF-8 request="Add discount codes to the cart" out=terminal.js
  approve=approve edit="wants to edit" run="wants to run" all="all in this task" yes=y quit=quit cancel=cancel
fi
export HEDY_DATA_DIR="$work/data" LANG=$locale LC_ALL=$locale HEDY_LANGUAGE=$lang
python3 "$here/fake_model.py" $port "$lang" &
fake=$!
trap 'kill $fake 2>/dev/null; "$hedy" account remove glm --reassign spare >/dev/null 2>&1 || true; rm -rf "$work"' EXIT
sleep 1

# The sample repo: a cart total and its test.
mkdir -p "$work/data" "$work/tienda"
cd "$work/tienda"
git init -q -b main
git config user.name "Alex"
git config user.email alex@example.com
printf '# tienda\n\nA small shop backend. Tests: `python3 -m unittest -q`.\n' > README.md
printf '"""Cart totals."""\n\n\ndef total(items):\n    """Sum of price times quantity."""\n    return sum(price * qty for price, qty in items)\n' > cart.py
printf 'import unittest\n\nfrom cart import total\n\n\nclass TotalTest(unittest.TestCase):\n    def test_total(self):\n        self.assertEqual(total([(10, 2), (5, 1)]), 25)\n\n\nif __name__ == "__main__":\n    unittest.main()\n' > test_cart.py
printf '__pycache__/\n' > .gitignore
git add -A
git commit -qm "First commit"

"$hedy" account add Spare --claude --no-login >/dev/null
"$hedy" account add GLM --api glm --api-url "http://127.0.0.1:$port/glm" --no-login >/dev/null
echo sk-good | "$hedy" account login glm >/dev/null
"$hedy" use glm >/dev/null
"$hedy" permissions manual >/dev/null

# Approve the plan, allow the first edit, Shift+Tab to accept edits, allow the
# tests for the rest of the task, then quit the end menu; accept with Enter.
STEPS="[[\"expect\",\"$approve\",20],[\"sleep\",1.6],[\"send\",\"\\r\"],[\"expect\",\"$edit\",30],[\"expect\",\"$all\"],[\"sleep\",1.4],[\"send\",\"$yes\"],[\"expect\",\"$edit\",30],[\"expect\",\"$all\"],[\"sleep\",1.2],[\"send\",\"\\u001b[Z\"],[\"expect\",\"$run\",30],[\"expect\",\"$all\"],[\"sleep\",1.2],[\"send\",\"t\"],[\"expect\",\"$quit\",40],[\"sleep\",1.4],[\"send\",\"q\"]]" \
  python3 "$here/drive.py" "$work/do" "$work/tienda" -- "$hedy" do "$request" >/dev/null
STEPS="[[\"expect\",\"$cancel\",20],[\"sleep\",1.4],[\"send\",\"\\r\"]]" \
  python3 "$here/drive.py" "$work/accept" "$work/tienda" -- "$hedy" task accept >/dev/null
python3 "$here/frames.py" "$work/do" "$work/accept" "$here/../scene/$out"
