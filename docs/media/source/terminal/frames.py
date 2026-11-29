# Turns a recorded pty stream (drive.py's .bin + .times.json) into screen frames
# with colors: [{t, lines: [html]}], one per chunk the terminal received.
import json, re, sys, html
def frames(binpath, times):
    raw = open(binpath, "rb").read().decode("utf-8", errors="replace")
    braw = open(binpath, "rb").read()
    lines = [[]]; st = {"row": 0, "col": 0}; style = [None, False, False]  # color, bold, dim
    out = []
    def put(ch):
        line = lines[st["row"]]
        while len(line) < st["col"]: line.append((" ", (None, False, False)))
        cell = (ch, tuple(style))
        if st["col"] < len(line): line[st["col"]] = cell
        else: line.append(cell)
        st["col"] += 1
    def snapshot():
        res = []
        for line in lines:
            # rstrip blanks
            while line and line[-1][0] == " " and line[-1][1][0] is None: line = line[:-1]
            h = ""; cur = None; buf = ""
            def flush():
                nonlocal h, buf
                if not buf: return
                c, b, d = cur
                css = []
                if c: css.append(f"color:{c}")
                if b: css.append("font-weight:700")
                if d: css.append("opacity:.6")
                t = html.escape(buf)
                h += f'<span style="{";".join(css)}">{t}</span>' if css else t
                buf = ""
            for ch, s in line:
                if s != cur: flush(); cur = s
                buf += ch
            flush()
            res.append(h)
        while res and res[-1] == "": res.pop()
        return res
    # map byte offsets to char offsets
    bounds = []
    for t, b in times:
        bounds.append((t, len(braw[:b].decode("utf-8", errors="replace"))))
    i = 0; bi = 0
    while i < len(raw):
        c = raw[i]
        if c == "\x1b":
            m = re.match(r"\x1b\[([0-9;?]*)([A-Za-z])", raw[i:])
            if m:
                p = m.group(1); k = m.group(2); n = int(p) if p.isdigit() else 1
                if k == "K": lines[st["row"]] = lines[st["row"]][:st["col"]] if p in ("", "0") else []
                elif k == "A": st["row"] = max(0, st["row"] - n)
                elif k == "C": st["col"] += n
                elif k == "D": st["col"] = max(0, st["col"] - n)
                elif k == "m":
                    parts = [x for x in p.split(";") if x] or ["0"]
                    j = 0
                    while j < len(parts):
                        x = parts[j]
                        if x == "0": style[:] = [None, False, False]
                        elif x == "1": style[1] = True
                        elif x == "2": style[2] = True
                        elif x == "22": style[1] = style[2] = False
                        elif x == "39": style[0] = None
                        elif x == "38" and parts[j+1] == "2":
                            style[0] = "#%02x%02x%02x" % tuple(int(v) for v in parts[j+2:j+5]); j += 4
                        j += 1
                i += m.end()
            else:
                i += 1
        else:
            if c == "\r": st["col"] = 0
            elif c == "\n":
                st["row"] += 1
                if st["row"] == len(lines): lines.append([])
                st["col"] = 0
            elif c >= " " or c == "\t": put(c)
            i += 1
        while bi < len(bounds) and i >= bounds[bi][1]:
            snap = snapshot()
            if not out or out[-1]["lines"] != snap: out.append({"t": bounds[bi][0], "lines": snap})
            bi += 1
    return out
do = frames(sys.argv[1] + ".bin", json.load(open(sys.argv[1] + ".times.json")))
acc = frames(sys.argv[2] + ".bin", json.load(open(sys.argv[2] + ".times.json")))
open(sys.argv[3], "w").write("// Real screens of `hedy do` and `hedy task accept` (English, a scripted API-key\n// agent on a sample repo), recorded in a pty: frames with their second.\n// Made with docs/media/source/terminal/frames.py; see the README there.\nwindow.TERMINAL = " + json.dumps({"do": do, "accept": acc}, ensure_ascii=False) + ";\n")
print(len(do), len(acc), do[-1]["t"], acc[-1]["t"])
