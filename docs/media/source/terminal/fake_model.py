# Scripted fake OpenAI-compatible API for the README/video terminal capture.
#   python3 fake_model.py <port> [en|es]   (the language of what the agent says)
import json, sys, time
from http.server import BaseHTTPRequestHandler, HTTPServer
DELAY = 0.6
ES = len(sys.argv) > 2 and sys.argv[2] == "es"
SAYS = {
    "look": "Mirando el carrito primero." if ES else "Looking at the cart first.",
    "plan": (
        "## Plan\nSupone: un código descuenta un porcentaje de todo el carrito.\n\n1. Agregar una tabla `CODES` y un `code` opcional a `total()` en `cart.py`.\n2. Probar un código conocido y uno desconocido en `test_cart.py`.\n3. Correr `python3 -m unittest -q`.\n\nArchivos: cart.py, test_cart.py."
        if ES
        else "## Plan\nAssumes: a code takes a percent off the whole cart.\n\n1. Add a `CODES` table and an optional `code` to `total()` in `cart.py`.\n2. Test a known and an unknown code in `test_cart.py`.\n3. Run `python3 -m unittest -q`.\n\nFiles: cart.py, test_cart.py."
    ),
    "done": (
        "Listo: `total()` acepta un código de descuento (WELCOME10 descuenta 10 %) y los tests pasan, el nuevo incluido."
        if ES
        else "Done: `total()` takes a discount code (WELCOME10 is 10 % off) and the tests pass, the new one included."
    ),
}
OLD = 'def total(items):\n    """Sum of price times quantity."""\n    return sum(price * qty for price, qty in items)\n'
NEW = 'CODES = {"WELCOME10": 10}\n\n\ndef total(items, code=None):\n    """Price times quantity, less a discount code\'s percent."""\n    subtotal = sum(price * qty for price, qty in items)\n    off = CODES.get((code or "").upper(), 0)\n    return subtotal * (100 - off) / 100\n'
TOLD = '        self.assertEqual(total([(10, 2), (5, 1)]), 25)\n'
TNEW = TOLD + '\n    def test_discount_code(self):\n        self.assertEqual(total([(10, 2)], "welcome10"), 18)\n        self.assertEqual(total([(10, 2)], "NOPE"), 20)\n'
class H(BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def reply(self, code, body):
        data = json.dumps(body).encode()
        self.send_response(code); self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(data))); self.end_headers(); self.wfile.write(data)
    def good(self): return self.headers.get("Authorization") == "Bearer sk-good"
    def do_GET(self):
        if self.path.endswith("/models"):
            if not self.good(): return self.reply(401, {"error": {"message": "invalid api key"}})
            return self.reply(200, {"data": [{"id": "glm-5.3"}, {"id": "glm-5.3-air"}]})
        self.reply(404, {})
    def call(self, i, name, args, text=""):
        return {"role": "assistant", "content": text,
                "tool_calls": [{"id": f"c{i}", "type": "function", "function": {"name": name, "arguments": json.dumps(args)}}]}
    def do_POST(self):
        n = int(self.headers.get("Content-Length", 0))
        body = json.loads(self.rfile.read(n) or b"{}")
        if not self.good(): return self.reply(401, {"error": {"message": "invalid api key"}})
        time.sleep(DELAY)
        msgs = body.get("messages", [])
        tools = [t["function"]["name"] for t in body.get("tools", [])]
        usage = {"prompt_tokens": 2400, "completion_tokens": 160, "prompt_cache_hit_tokens": 2000}
        last_user = max([i for i, m in enumerate(msgs) if m.get("role") == "user"] or [0])
        names = [c["function"]["name"] for m in msgs[last_user+1:] for c in (m.get("tool_calls") or [])]
        first_user = next((str(m.get("content")) for m in msgs if m.get("role") == "user"), "")
        if "commit message" in first_user or "mensaje de commit" in first_user:
            msg = {"role": "assistant", "content": "feat(cart): take discount codes in the total"}
        elif not tools or not any(w in first_user.lower() for w in ("discount", "descuento")):
            msg = {"role": "assistant", "content": "OK."}
        elif "write_file" not in tools:
            if "read_file" not in names:
                msg = self.call(1, "read_file", {"path": "cart.py"})
            else:
                msg = {"role": "assistant", "content": SAYS["plan"]}
        else:
            seq = [
                ("list_files", {"path": "."}, SAYS["look"]),
                ("search", {"pattern": "total"}, ""),
                ("read_file", {"path": "cart.py"}, ""),
                ("edit_file", {"path": "cart.py", "old_string": OLD, "new_string": NEW}, ""),
                ("edit_file", {"path": "test_cart.py", "old_string": TOLD, "new_string": TNEW}, ""),
                ("run_command", {"command": "python3 -m unittest -q"}, ""),
            ]
            k = len(names)
            if k < len(seq):
                name, args, text = seq[k]
                msg = self.call(k, name, args, text)
            else:
                msg = {"role": "assistant", "content": SAYS["done"]}
        self.reply(200, {"choices": [{"message": msg, "finish_reason": "stop"}], "usage": usage})
HTTPServer(("127.0.0.1", int(sys.argv[1])), H).serve_forever()
