# Fa partire un comando come in un terminale vero, e preme un tasto quando negli appunti c'è qualcosa.
import os, pty, select, subprocess, sys, time
tasto = {"invio": b"\n", "ctrl-c": b"\x03"}[sys.argv[1]]
appunti = lambda: subprocess.run(["pbpaste"], capture_output=True).stdout
subprocess.run(["pbcopy"], input=b"")
pid, fd = pty.fork()
if pid == 0:
    os.execv(sys.argv[2], sys.argv[2:])
detto, premuto, fine = b"", False, time.time() + 100
while time.time() < fine:
    if select.select([fd], [], [], 0.5)[0]:
        try:
            pezzo = os.read(fd, 65536)
        except OSError:
            break
        if not pezzo:
            break
        detto += pezzo
    if not premuto and b"premi Invio, cos" in detto and appunti():
        open("dagli-appunti", "wb").write(appunti())
        os.write(fd, tasto)
        premuto = True
else:
    os.kill(pid, 9)
    print("TEMPO SCADUTO")
stato = os.waitstatus_to_exitcode(os.waitpid(pid, 0)[1])
print(detto.decode(errors="replace").replace("\r", ""))
print(f"ESCE {stato}, tasto premuto: {premuto}, APPUNTI DOPO: {len(appunti())}")
