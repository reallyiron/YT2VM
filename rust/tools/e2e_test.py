import json, os, sys, time, subprocess, socket, shutil, base64, urllib.request, re
HERE = os.path.dirname(os.path.abspath(__file__))
BIN = os.environ.get("YT2VM_BIN") or os.path.join(HERE, "..", "target", "debug", "yt2vm")
ASSETS = os.path.join(HERE, "..", "assets")
KC = json.load(open(f"{ASSETS}/keycodes.json"))["RAW"]
op = urllib.request.build_opener(urllib.request.ProxyHandler({}))
res = []

def check(name, ok, info=""):
    res.append(bool(ok))
    print(("PASS " if ok else "FAIL ") + name + ("" if ok else f"  [{str(info)[:600]}]"), flush=True)

def free_port():
    s = socket.socket(); s.bind(("127.0.0.1", 0)); p = s.getsockname()[1]; s.close(); return p

home = os.path.join(HERE, "home")
shutil.rmtree(home, ignore_errors=True); os.makedirs(home)
for f in ("vbox_calls.jsonl", "vbox_state.json", "FAIL_RESTORE"):
    try: os.remove(os.path.join(HERE, f))
    except FileNotFoundError: pass
json.dump({"running": True}, open(os.path.join(HERE, "vbox_state.json"), "w"))
ytp, ovp = free_port(), free_port()
settings = {"youtube_url": f"http://127.0.0.1:{ytp}/@testchan", "vm_name": "TestVM", "vbox_path": os.path.join(HERE, "fakevbox"),
            "viewer_cooldown": 0, "typing_speed": 0, "key_delay": 0, "vote_needed_revert": 2, "custom_keep_me": {"x": [1, 2]},
            "custom_commands": {"!np": "!combo win+r | !wait 1 | !send notepad"}, "stats_interval": 5}
json.dump(settings, open(os.path.join(home, "settings.json"), "w"), indent=4)
mock = subprocess.Popen([sys.executable, os.path.join(HERE, "mockyt.py"), str(ytp)])
time.sleep(0.5)
env = dict(os.environ, YT2VM_HOME=home, YT2VM_PORT=str(ovp), YT2VM_YT_BASE=f"http://127.0.0.1:{ytp}", FAKEVBOX_DIR=HERE)
logf = open(os.path.join(HERE, "rust_out.txt"), "w")
proc = subprocess.Popen([BIN, "--headless"], env=env, stdout=logf, stderr=subprocess.STDOUT, stdin=subprocess.PIPE)

def get(path, port=None):
    with op.open(f"http://127.0.0.1:{port or ovp}{path}", timeout=5) as r:
        return r.read()

def jget(path):
    return json.loads(get(path))

def push(items):
    op.open(urllib.request.Request(f"http://127.0.0.1:{ytp}/test/push", data=json.dumps(items).encode(), method="POST"), timeout=5).read()

def calls():
    try:
        return [json.loads(l)["a"] for l in open(os.path.join(HERE, "vbox_calls.jsonl"))]
    except FileNotFoundError:
        return []

def input_calls(since=0):
    return [c for c in calls()[since:] if c[:1] == ["controlvm"] and c[2:3] and c[2] in ("keyboardputscancode", "keyboardputstring")]

def wait_for(fn, t=10):
    end = time.time() + t
    while time.time() < end:
        try:
            v = fn()
        except Exception:
            v = None
        if v: return v
        time.sleep(0.2)
    try:
        return fn()
    except Exception as e:
        return None

def feed():
    return jget("/pulse_feed?after=-1")

def feed_has(sub):
    return any(sub in (i.get("m") or "") for i in feed()["items"])

nid = [0]
def say(name, text, badge=None):
    nid[0] += 1
    it = {"id": f"m{nid[0]}", "name": name, "text": text}
    if badge: it["badge"] = badge
    push([it])

def hx(seq):
    return [format(b, "02x") for b in seq]

def brk(seq):
    return [b if b in (0xE0, 0xE1) else b | 0x80 for b in seq]

try:
    check("overlay server up", wait_for(lambda: get("/overlay_cfg"), 10))
    check("connects to the mock YouTube chat", wait_for(lambda: feed_has("connected to yt chat"), 15), feed())
    reqs = json.loads(get("/test/requests", ytp))
    posts = [r for r in reqs if r["m"] == "POST"]
    cont = urllib.parse.unquote(posts[0]["body"]["continuation"]) if posts else ""
    raw = base64.urlsafe_b64decode(cont + "=" * (-len(cont) % 4)) if cont else b""
    from pytchat.paramgen import liveparam as _lp
    hdr_ok = _lp._header("AbCdEfGhIjK", "UCtestchannel1234567890A") in raw
    hdr_bad = _lp._header("abcdefghijk", "UCtestchannel1234567890A") in raw
    check("@channel/live resolved with the right upper/lower case video id (Python lowercased it)", hdr_ok and not hdr_bad, raw[:80])
    check("continuation header byte-identical to pytchat's (video id + channel id from /embed)", hdr_ok)
    check("innertube body looks like pytchat's", posts and posts[0]["body"]["context"]["client"]["clientName"] == "WEB" and posts[0]["body"]["context"]["client"]["clientVersion"].startswith("2."), posts[:1])
    wait_for(lambda: len([r for r in json.loads(get("/test/requests", ytp)) if r["m"] == "POST"]) >= 2, 8)
    posts = [r for r in json.loads(get("/test/requests", ytp)) if r["m"] == "POST"]
    check("next request uses the returned continuation + visitorData", len(posts) >= 2 and posts[1]["body"]["continuation"] == "next-1" and posts[1]["body"]["context"]["client"]["visitorData"] == "VISITOR123", posts[1:2])
    check("backlog message skipped (not run)", not any(c[2:3] == ["keyboardputscancode"] and c[3:] == hx(KC["a"]) for c in input_calls()))

    base = len(calls())
    say("pixelwolf_77", "!type Hi there")
    check("viewer !type -> keyboardputstring", wait_for(lambda: any(c[2:] == ["keyboardputstring", "Hi there"] for c in input_calls(base)), 8), input_calls(base))
    f = feed()
    pw = [i for i in f["items"] if i.get("name") == "pixelwolf_77"]
    check("message in Pulse feed with YouTube label + 128px avatar", pw and pw[0]["src"] == "YouTube" and pw[0]["av"] == "https://yt3.ggpht.com/ytc/pixelwolf_77=s128-c-k-no-rj", pw[:1])

    base = len(calls())
    say("pixelwolf_77", "!key enter")
    check("!key enter -> press+release scancodes", wait_for(lambda: [c[3:] for c in input_calls(base)] == [hx(KC["enter"]), hx(brk(KC["enter"]))], 8), input_calls(base))

    base = len(calls())
    say("SkyHopper", "!combo ctrl+shift+esc")
    exp = [hx(KC["ctrl"]), hx(KC["shift"]), hx(KC["esc"]), hx(brk(KC["esc"])), hx(brk(KC["shift"])), hx(brk(KC["ctrl"]))]
    check("!combo presses in order, releases in reverse", wait_for(lambda: [c[3:] for c in input_calls(base)] == exp, 8), [c[3:] for c in input_calls(base)])

    base = len(calls())
    t0 = time.time()
    say("ByteRunner", "!np")
    def chain_done():
        ic = input_calls(base)
        return ic if any(c[2:] == ["keyboardputstring", "notepad"] for c in ic) and ic[-1][3:] == hx(brk(KC["enter"])) else None
    ic = wait_for(chain_done, 12)
    lw, rk = KC["lwin"], KC["r"]
    first = ic[0][3:] if ic else None
    check("custom macro !np expands to combo | wait | send", ic and first == hx(lw) and any(c[2:] == ["keyboardputstring", "notepad"] for c in ic), ic)
    lines = open(os.path.join(HERE, "vbox_calls.jsonl")).read().splitlines()[base:]
    ts = [(json.loads(l)["t"], json.loads(l)["a"]) for l in lines]
    t_combo = max([t for t, a in ts if a[3:] == hx(brk(lw))] or [0])
    t_send = min([t for t, a in ts if a[2:] == ["keyboardputstring", "notepad"]] or [0])
    check("!wait 1 really waits ~1s between steps", 0.85 <= t_send - t_combo <= 2.5, t_send - t_combo)

    base = len(calls())
    say("Voter1", "!revert")
    check("first !revert vote shows 1/2 in the feed", wait_for(lambda: any(v.get("type") == "!revert" and v.get("have") == 1 for v in (feed()["vote"].get("items") or [])), 6), feed()["vote"])
    say("Voter2", "!revert")
    check("second vote passes -> snapshot restore of target 'snap2'", wait_for(lambda: any(c[:4] == ["snapshot", "TestVM", "restore", "snap2"] for c in calls()[base:]), 20), calls()[base:])
    check("VM status banner: Reverted Successfully!", wait_for(lambda: jget("/vmstatus.json").get("text") == "Reverted Successfully!", 25), jget("/vmstatus.json"))
    vs = jget("/vmstatus.json")
    check("banner shows 'vote passed' and how long it took", vs.get("sub") == "vote passed" and vs.get("kind") == "ok" and vs.get("took") is not None, vs)
    check("vote result announced in chat", feed_has("passed (2/2)"))

    say("ModGuy", "!lockdown", badge="MODERATOR")
    check("mod !lockdown flashes + logs", wait_for(lambda: feed_has("commands locked by ModGuy"), 8) and jget("/flash.json").get("text") == "LOCKED - mods only", jget("/flash.json"))
    base = len(calls())
    say("pixelwolf_77", "!key a")
    say("ModGuy", "!key b", badge="MODERATOR")
    wait_for(lambda: any(c[3:] == hx(KC["b"]) for c in input_calls(base)), 8)
    time.sleep(1.0)
    ic = [c[3:] for c in input_calls(base)]
    check("locked: viewer ignored, mod still works", hx(KC["b"]) in ic and hx(KC["a"]) not in ic, ic)
    say("pixelwolf_77", "!unlock")
    time.sleep(1.2)
    check("viewer can't !unlock", "commands locked" in json.dumps(feed()) and jget("/flash.json").get("text") == "LOCKED - mods only")
    say("ModGuy", "!unlock", badge="MODERATOR")
    check("mod !unlock reopens", wait_for(lambda: jget("/flash.json").get("text") == "chat open again", 6))

    say("TheOwner", "!protect", badge="OWNER")
    wait_for(lambda: feed_has("vm protection -> PROTECTED"), 8)
    base = len(calls())
    say("Sneaky", "!type shutdown /s /t 0")
    check("protect mode blocks a dangerous viewer payload", wait_for(lambda: feed_has("[warn] blocked sneaky: blocked term"), 8) and not input_calls(base), feed()["items"][-3:])
    say("Sneaky2", "!type 5hutd0wn")
    check("leetspeak variant blocked too", wait_for(lambda: feed_has("[warn] blocked sneaky2"), 8))
    say("TheOwner", "!protect", badge="OWNER")
    wait_for(lambda: feed_has("UNLOCKED (everything allowed)"), 8)

    say("ModGuy", "!slowmode 3", badge="MODERATOR")
    wait_for(lambda: jget("/flash.json").get("text", "").startswith("slowmode"), 6)
    time.sleep(0.5)
    s = json.load(open(os.path.join(home, "settings.json")))
    check("settings saved by !slowmode keep unknown keys + same file format", s.get("viewer_cooldown") == 3.0 and s.get("custom_keep_me") == {"x": [1, 2]} and s.get("vm_name") == "TestVM" and "    \"youtube_url\"" in open(os.path.join(home, "settings.json")).read(), {k: s.get(k) for k in ("viewer_cooldown", "custom_keep_me")})
    base = len(calls())
    say("Fast", "!key 1"); time.sleep(0.15); say("Fast", "!key 2")
    wait_for(lambda: input_calls(base), 6); time.sleep(1.5)
    ic = [c[3:] for c in input_calls(base)]
    check("slowmode 3s: second quick command from same viewer dropped", hx(KC["1"]) in ic and hx(KC["2"]) not in ic, ic)
    say("ModGuy", "!slowmode 0", badge="MODERATOR"); time.sleep(1.5)

    for i in range(9):
        say("Spammer", f"!key {i % 10}")
    check("rate limit kicks in (8th command in 10s)", wait_for(lambda: feed_has("blocked spammer: spam"), 10), [i["m"] for i in feed()["items"][-4:]])

    base = len(calls())
    say("ModGuy", "!abs 100 100", badge="MODERATOR")
    check("mouse on Linux CLI mode warns once instead of failing silently", wait_for(lambda: feed_has("mouse commands can&#39;t reach the VM"), 8), [i["m"] for i in feed()["items"][-3:]])

    open(os.path.join(HERE, "FAIL_RESTORE"), "w").close()
    say("ModGuy", "!revert", badge="MODERATOR")
    check("failed restore -> Revert Failed :( (not a fake success)", wait_for(lambda: jget("/vmstatus.json").get("text") == "Revert Failed :(", 60), jget("/vmstatus.json"))
    check("restore retried 3 times", sum(1 for c in calls() if c[:3] == ["snapshot", "TestVM", "restore"]) >= 1 + 3 * 1, None)
    os.remove(os.path.join(HERE, "FAIL_RESTORE"))

    say("ModGuy", "!makesnapshot e2e_snap", badge="MODERATOR")
    check("!makesnapshot takes it and makes it the revert target", wait_for(lambda: jget("/vmstatus.json").get("text") == "Snapshot Saved!", 20) and open(os.path.join(home, "snapshot.txt")).read() == "e2e_snap")

    say("ModGuy", "!flash hello stream", badge="MODERATOR")
    check("!flash -> /flash.json", wait_for(lambda: jget("/flash.json").get("text") == "hello stream", 6))
    proc.stdin.write(b"key tab\n"); proc.stdin.flush()
    base = len(calls())
    check("terminal console command runs as [console]", wait_for(lambda: feed_has("key tab"), 6))

    same = all(get(p) == open(f"{ASSETS}/overlays/{n}.html", "rb").read() for p, n in [("/pulse", "pulse"), ("/ogchat", "ogchat"), ("/clock", "clock"), ("/obs", "obs"), ("/debugchat", "debugchat"), ("/vmstatus", "pulse")])
    check("overlay pages byte-identical to the Python build", same)
    check("/stats has the Rust version filled in", b"0.1.0" in get("/stats") and b"{{VERSION}}" not in get("/stats"))
    check("/icons/mod.svg?c=ff0000 recolors", b'fill="#ff0000"' in get("/icons/mod.svg?c=ff0000"))
    sd = jget("/stats_data")
    check("viewer/like counts scraped from the watch page", wait_for(lambda: jget("/stats_data").get("viewers") == "42", 15) and jget("/stats_data").get("likes") == "7", sd)
    up = jget("/updates")
    check("/updates drains the buffer", isinstance(up, list) and len(up) > 0 and jget("/updates") == [])
    logs = json.load(open(os.path.join(home, "logs.json"))) if wait_for(lambda: os.path.exists(os.path.join(home, "logs.json")), 6) else []
    check("command log logs.json written like Python", any(e.get("command") == "!type Hi there" and e.get("username") == "pixelwolf_77" for e in logs), logs[:3])
finally:
    proc.terminate()
    try: proc.wait(5)
    except Exception: proc.kill()
    mock.terminate()
print(f"E2E DONE {sum(res)}/{len(res)}")
