# Drive a command in a pty: args: logfile cwd -- cmd...; steps from env STEPS as JSON list of
# ["expect", "regex"] | ["send", "text"] | ["sleep", s] | ["intr"]
import os, pty, sys, json, re, time, select, signal
log, cwd = sys.argv[1], sys.argv[2]
cmd = sys.argv[4:]
steps = json.loads(os.environ.get("STEPS", "[]"))
import fcntl, termios, struct
pid, fd = pty.fork()
if pid == 0:
    os.environ['TERM']='xterm-256color'
    os.chdir(cwd); os.execvp(cmd[0], cmd)
fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack('HHHH', 34, 88, 0, 0))
buf = b""; t0 = time.time(); chunks = []
def pump(timeout):
    global buf
    end = time.time() + timeout
    while time.time() < end:
        r, _, _ = select.select([fd], [], [], 0.1)
        if r:
            try: d = os.read(fd, 65536)
            except OSError: return False
            if not d: return False
            buf += d
            chunks.append((round(time.time()-t0,3), len(buf)))
    return True
pos = 0
marks = []
def expect(rx, timeout=20):
    global pos
    end = time.time() + timeout
    while True:
        m = re.search(rx.encode(), buf[pos:])
        if m:
            pos += m.end(); return True
        if time.time() >= end or not pump(0.2): break
    m = re.search(rx.encode(), buf[pos:])
    if m: pos += m.end()
    return bool(m)
for st in steps:
    if st[0] == "expect":
        ok = expect(st[1], st[2] if len(st) > 2 else 20)
        marks.append((pos, f"<<expect {st[1]!r}: {'ok' if ok else 'TIMEOUT'} @{time.time()-t0:.1f}s>>"))
    elif st[0] == "send": os.write(fd, st[1].encode())
    elif st[0] == "sleep": pump(st[1])
    elif st[0] == "intr": os.write(fd, b"\x03")
    elif st[0] == "eof": os.write(fd, b"\x04")
    elif st[0] == "sh": os.system(st[1])
code = "?"
end = time.time() + float(os.environ.get("WAIT", "20"))
while time.time() < end:
    alive = pump(0.3)
    w, status = os.waitpid(pid, os.WNOHANG)
    if w:
        pump(0.3); code = os.waitstatus_to_exitcode(status); break
if code == "?":
    os.kill(pid, signal.SIGKILL); os.waitpid(pid, 0); code = "still running (killed)"
open(log + '.bin', 'wb').write(buf); json.dump(chunks, open(log + '.times.json', 'w'))
for at, text in reversed(marks):
    buf = buf[:at] + f"\n{text}\n".encode() + buf[at:]
out = buf.decode(errors="replace")
with open(log, "a") as f:
    f.write(f"$ {' '.join(cmd)}  (pty, cwd={cwd}, steps={steps})\n{out}\n[exit {code} @{time.time()-t0:.1f}s]\n\n")
print(out); print(f"[exit {code} @{time.time()-t0:.1f}s]")
