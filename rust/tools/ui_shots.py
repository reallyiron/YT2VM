import json, os, sys, time, subprocess, socket, shutil, urllib.request
HERE = os.path.dirname(os.path.abspath(__file__))
BIN = os.environ.get("YT2VM_BIN") or os.path.join(HERE, "..", "target", "debug", "yt2vm")
OUT = os.environ.get("YT2VM_SHOTS") or os.path.join(HERE, "shots")
os.makedirs(OUT, exist_ok=True)
op = urllib.request.build_opener(urllib.request.ProxyHandler({}))
def free_port():
    s = socket.socket(); s.bind(("127.0.0.1", 0)); p = s.getsockname()[1]; s.close(); return p
pages = sys.argv[1:] or ["dashboard", "vmconfig", "commands", "settings", "keys", "mouse", "macros", "quicktype", "winapps", "snapshots", "system", "overlays", "chattools", "moderation", "eventlog", "appearance", "help", "diagnostics", "discord"]
for page in pages:
    home = os.path.join(HERE, "uihome"); shutil.rmtree(home, ignore_errors=True); os.makedirs(home)
    json.dump({"running": True}, open(os.path.join(HERE, "vbox_state.json"), "w"))
    for f in ("vbox_calls.jsonl", "FAIL_RESTORE"):
        try: os.remove(os.path.join(HERE, f))
        except FileNotFoundError: pass
    open(os.path.join(home, "snapshot.txt"), "w").write("clean")
    ytp, ovp = free_port(), free_port()
    json.dump({"youtube_url": f"http://127.0.0.1:{ytp}/@testchan", "vm_name": "TestVM", "vbox_path": os.path.join(HERE, "fakevbox"), "viewer_cooldown": 0,
               "typing_speed": 0, "key_delay": 0, "vote_needed_revert": 3, "stats_interval": 5}, open(os.path.join(home, "settings.json"), "w"))
    mock = subprocess.Popen([sys.executable, os.path.join(HERE, "mockyt.py"), str(ytp)])
    time.sleep(0.4)
    env = dict(os.environ, YT2VM_HOME=home, YT2VM_PORT=str(ovp), YT2VM_YT_BASE=f"http://127.0.0.1:{ytp}", FAKEVBOX_DIR=HERE, YT2VM_PAGE=page, YT2VM_WINDOW="1520x900")
    proc = subprocess.Popen([BIN], env=env, stdout=open(os.path.join(HERE, f"ui_{page}.log"), "w"), stderr=subprocess.STDOUT)
    time.sleep(4)
    msgs = [("pixelwolf_77", "yo chat lets open paint", None), ("pixelwolf_77", "!combo win+r | !wait 1 | !send mspaint", None),
            ("MarieLund", "hej alle sammen!", None), ("SkyHopper", "!type hello from rust", "MODERATOR"), ("ByteRunner", "!revert", None),
            ("GlitchCat", "!revert", None), ("ReallyIron", "welcome in, this is the rust build", "OWNER"), ("Viewer42", "!key enter", None),
            ("ByteRunner", "gg the dashboard looks clean", None)]
    for i, (n, t, b) in enumerate(msgs):
        it = {"id": f"u{i}", "name": n, "text": t}
        if b: it["badge"] = b
        op.open(urllib.request.Request(f"http://127.0.0.1:{ytp}/test/push", data=json.dumps([it]).encode(), method="POST"), timeout=5).read()
        time.sleep(0.35)
    time.sleep(3 if page != "dashboard" else 1.2)
    if page == "dashboard":
        op.open(urllib.request.Request(f"http://127.0.0.1:{ytp}/test/push", data=json.dumps([{"id": "uX", "name": "ModGuy", "text": "!revert", "badge": "MODERATOR"}]).encode(), method="POST"), timeout=5).read()
        time.sleep(2.2)
    subprocess.run(["import", "-window", "root", "-crop", "1520x900+0+0", os.path.join(OUT, f"rust_{page}.png")])
    proc.terminate(); mock.terminate()
    try: proc.wait(5)
    except Exception: proc.kill()
    print("shot", page, flush=True)
