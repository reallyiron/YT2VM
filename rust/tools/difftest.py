import sys, os, runpy, json, random, string, subprocess, urllib.parse
here = os.path.dirname(os.path.abspath(__file__))
PY = os.path.join(here, "..", "..", "yt2vm.py")
BIN = os.environ.get("YT2VM_BIN") or os.path.join(here, "..", "target", "debug", "yt2vm")
work = os.path.join(here, "pywork")
os.makedirs(work, exist_ok=True)
os.chdir(work)
sys.argv = ["yt2vm.py", "--no-install"]
g = runpy.run_path(PY, run_name="yt2vm_mod")
CPA = g["ChatPlaysApp"]
random.seed(1234)
cases = []

def add(f, *a):
    cases.append({"f": f, "a": list(a)})

layouts = list(g["_layouts"].keys())
chars = set(string.printable) - set("\r\x0b\x0c")
for L in g["_layouts"].values():
    for lv in ("noshift", "shift", "altgr"):
        chars |= set(L.get(lv, {}).keys())
chars |= set("éèêëñÑÆæØøÅåßÄÖÜäöü€£¥§°²³µ´`¨~^İıŞşĞğÇç中文😀\u00a0")
for L in layouts:
    for ch in sorted(chars):
        add("typed", ch, L)
add("typed", "a", "NOPE")

vocab = ["!type", "!send", "!key", "!combo", "!wait", "!say", "!flash", "!t", "!k", "!c", "!w", "!revert", "!run", "!cmd", "!click", "!abs",
         "!unknown", "!TYPE", "!Key", "hello", "world", "win+r", "enter", "1", "2s", "500ms", "|", " | ", "||", "!!type", "x!type", "!type|!key",
         "!macro1", "!macro2", "!deep", "!list", "notepad", "ünïcödé", "😀", "!ai", "!teach", "!changevm", "!lc", "tab", "!mymac"]
custom = {"!macro1": "!combo win+r | !wait 1 | !send notepad", "!macro2": {"value": ["key enter", "!type hi"]},
          "!deep": "!deep2", "!deep2": "!deep3", "!deep3": "!deep4", "!deep4": "!deep5", "!deep5": "!type bottom",
          "!list": ["combo ctrl+c", "wait 0.5", "!send pasted"], "!mymac": {"value": "say hello | type x"}}
fixed = ["!combo win+r | !wait 1 | !send notepad", "!say hi !type x", "!type hello !key enter", "!type a | !key enter", "!type|!key enter",
         "  !type   spaced   out  ", "!flash big !news | !key tab", "!unknown thing", "!t hi | !k enter", "!macro1", "!macro2 | !key esc",
         "!deep", "!list", "!mymac", "!type !key", "!key enter|", "|!key enter", "!type ünï 😀 | !key enter", "!TYPE upper", "!", "!!", "",
         "nothing here", "!type a\t|\t!key b", "!w 2 | !w 500ms | !k a", "!say a | b !type c", "!ai hello !type x | !key y"]
for m in fixed:
    for p in ("!", "?", ".."):
        add("split", m.replace("!", p) if p != "!" else m, p, {k.replace("!", p, 1) if p != "!" else k: v for k, v in custom.items()})
for _ in range(3000):
    n = random.randint(1, 9)
    msg = random.choice(["", " "]).join(random.choice(vocab) + random.choice([" ", "", "  ", "\t"]) for _ in range(n))
    add("split", msg, "!", custom)

danger = ["shutdown /s", "please SHUTDOWN", "sh0tdown", "5hutd0wn now", "s h u t d o w n", "rundll32 x", "r u n d l l 3 2",
          "format c:", "formatting", "reg delete hklm", "iplogger.org", "grabify link", "1pl0gger", "hello world", "net user admin",
          "net   user", "c1ph3r", "cipher", "powershell -enc", "powershell -e abc", "certutil -urlcache -f", "taskkill /f /im x.exe",
          "t4skk1ll", "icanhazip.com", "what is my ip", "notepad", "calc", "mspaint", "!type hello", "wmic process", "fsutil file",
          "ŝhutdown", "SHUTDOWN", "shutdo wn", "shhhuuutttdddooowwwnnn", "del /f x", "del  /f x", "ipapi", "ip-api.com"]
for _ in range(1500):
    danger.append("".join(random.choice(string.ascii_letters + string.digits + " @$!|+/-.") for _ in range(random.randint(1, 30))))
for d in danger:
    add("danger", d)
    add("norm", d)

waits = ["2", "2s", "500ms", "1.5sec", "3secs", "1m", "2min", "", "abc", "nan", "inf", "-inf", "-5", " 2 s ", "1e1", "1_0", "0.25s",
         "99", "100ms", "5 min", ".5", "5.", "+3", "1__0", "_1", "1e400", "0x10", "١٢", "3 S", "2MS"]
for w in waits:
    add("wait", w)
xs = ["10 20", "10,20", "10, 20", "-5 7", "99999 3", "a b", "1", "1 2 3", "1.9 2.2", "1e3 5", "", " 5   6 ", "+4 -4", "1_0 2", "inf 3", "nan 2"]
for x in xs:
    add("xy", x, 0, 16384)
    add("xy", x, -5000, 5000)
    for tok in x.split() or [""]:
        add("safeint", tok)
for _ in range(200):
    add("liveparam", "".join(random.choice(string.ascii_letters + string.digits + "-_") for _ in range(11)),
        "UC" + "".join(random.choice(string.ascii_letters + string.digits + "-_") for _ in range(22)),
        [random.randint(1_600_000_000_000_000, 1_800_000_000_000_000) for _ in range(5)])
for u in ["https://yt3.ggpht.com/a=s64", "//yt3.ggpht.com/b", "http://yt3.ggpht.com/x", "javascript:alert(1)", "https://evil.com/a.png",
          "https://ggpht.com.evil.com/a", 'https://yt3.ggpht.com/a" onerror="x', "https://yt3.ggpht.com/a b", "https://cdn.discordapp.com/avatars/1/2.png?size=128",
          "https://media.discordapp.net/x", "https://user@yt3.ggpht.com/a", "https://yt3.ggpht.com:443/a", "https://yt3.ggpht.com/" + "a" * 800, "", "https://discord.com/x",
          "https://YT3.GGPHT.COM/a", "https://lh3.googleusercontent.com/x=s88-c"]:
    add("avatar", u)
for t in ["<b>hi</b>", "a & b", "'q' \"d\"", "plain", "😀 <>", ""]:
    add("escape", t)
for t in ["abc", "a=b", "a+b/c", "x_y-z.~", "ü", "a b", "=="]:
    add("quote", t)
for act in ["revert", "restartvm", "startvm", "shutdown", "changevm", "fixvm", "forcefixvm", "makesnapshot", "remake2", "weird"]:
    for u in ["vote_passed", "[watchdog]", "[console]", "", "pixelwolf_77", "dc_MarieLund", "@SkyHopper", "  spaced  "]:
        add("maint", act, u)
for n in ["youtube", "discord", "mod", "owner", "eye", "likes", "nope", "MOD"]:
    for c in [None, "ff0000", "#00ff00", "zzz", "#12"]:
        add("icon", n, c)

def mk(kind, **kw):
    r = {"id": kw.get("id", "id1"), "timestampUsec": "1700000000000000", "authorName": {"simpleText": kw.get("name", "Viewer")},
         "authorPhoto": {"thumbnails": [{"url": "https://yt3.ggpht.com/s32"}, {"url": "https://yt3.ggpht.com/a=s64-c-k"}]},
         "authorExternalChannelId": "UCxxxxxxxxxxxxxxxxxxxxxx",
         "message": {"runs": kw.get("runs", [{"text": "hello "}, {"emoji": {"emojiId": "x/y", "shortcuts": [":wave:"], "image": {"thumbnails": [{"url": "u"}]}}}, {"text": " !type hi"}])}}
    if "badges" in kw:
        r["authorBadges"] = kw["badges"]
    if kind == "liveChatPaidMessageRenderer":
        r["purchaseAmountText"] = {"simpleText": "$5.00"}
        r["bodyBackgroundColor"] = 1
    return {"addChatItemAction": {"item": {kind: r}}}
items = [mk("liveChatTextMessageRenderer"),
         mk("liveChatTextMessageRenderer", badges=[{"liveChatAuthorBadgeRenderer": {"icon": {"iconType": "MODERATOR"}}}], name="Mod1", id="m"),
         mk("liveChatTextMessageRenderer", badges=[{"liveChatAuthorBadgeRenderer": {"icon": {"iconType": "OWNER"}}}], name="Own", id="o"),
         mk("liveChatTextMessageRenderer", badges=[{"liveChatAuthorBadgeRenderer": {"customThumbnail": {"thumbnails": [{"url": "b"}]}}}], name="Mem", id="me"),
         mk("liveChatTextMessageRenderer", badges=[{"liveChatAuthorBadgeRenderer": {"icon": {"iconType": "VERIFIED"}}}, {"liveChatAuthorBadgeRenderer": {"icon": {"iconType": "MODERATOR"}}}], name="VM", id="v"),
         mk("liveChatTextMessageRenderer", runs=[{"text": "plain only"}], id="p"),
         mk("liveChatTextMessageRenderer", runs=[], id="e"),
         mk("liveChatPaidMessageRenderer", id="sc")]
for it in items:
    add("parseitem", it)

def py(c):
    f, a = c["f"], c["a"]
    if f == "typed":
        mods, codes = g["get_typed_codes"](a[0], a[1])
        seq = []
        for m in mods: seq += list(m)
        seq += list(codes)
        seq += [(b if b in (0xE0, 0xE1) else (b | 0x80)) for b in codes]
        for m in reversed(mods): seq += [(b if b in (0xE0, 0xE1) else (b | 0x80)) for b in m]
        if g["is_dead_key"](a[0], a[1]): seq += [0x39, 0xB9]
        return seq
    if f == "split":
        class FS: pass
        fs = FS(); fs.command_prefix = a[1]; fs.custom_commands = a[2]; fs.plugins = None
        fs._osvote_style = lambda: "cmd"; fs.osvote_cmd_name = lambda: "changevm"; fs._osvote_direct_aliases = lambda: []
        fs._split_chain = lambda msg, depth=0, trusted=False: CPA._split_chain(fs, msg, depth, trusted)
        return [[s, t] for s, t in CPA._split_chain(fs, a[0])]
    if f == "danger": return g["payload_is_dangerous"](a[0])
    if f == "norm": return g["normalize_payload"](a[0])
    if f == "wait": return g["_wait_seconds"](a[0])
    if f == "xy":
        r = g["parse_xy"](a[0], a[1], a[2]); return list(r) if r else None
    if f == "safeint": return g["safe_int"](a[0], None)
    if f == "liveparam":
        from pytchat.paramgen import liveparam
        return liveparam._build(a[0], a[1], *a[2], False)
    if f == "avatar": return g["safe_avatar_url"](a[0])
    if f == "escape": return g["escape_html"](a[0])
    if f == "quote": return urllib.parse.quote(a[0])
    if f == "maint":
        class FS: pass
        fs = FS()
        m = CPA._MAINT_MSGS.get(a[0], (f"Running {a[0]}...", f"{a[0]} Done!", f"{a[0]} Failed :("))
        return list(m) + [CPA._maint_who(fs, a[1])]
    if f == "icon": return g["overlay_icon_svg"](a[0], a[1])
    if f == "parseitem":
        from pytchat.processors.default.processor import DefaultProcessor
        res = DefaultProcessor().process([{"video_id": "v", "timeout": 1, "chatdata": [a[0]]}])
        if not res.items: return None
        c = res.items[0]
        return {"id": c.id, "name": c.author.name, "img": c.author.imageUrl, "owner": c.author.isChatOwner, "mod": c.author.isChatModerator,
                "member": c.author.isChatSponsor, "verified": c.author.isVerified, "msg": c.message}

pyres = []
for c in cases:
    try:
        pyres.append(py(c))
    except Exception as e:
        pyres.append({"PYERR": f"{type(e).__name__}: {e}"})
inp = "\n".join(json.dumps(c, ensure_ascii=False) for c in cases) + "\n"
out = subprocess.run([BIN, "--difftest"], input=inp, capture_output=True, text=True, timeout=300).stdout.splitlines()
assert len(out) == len(cases), (len(out), len(cases))
by = {}
fails = []
for c, p, r in zip(cases, pyres, out):
    rv = json.loads(r)
    ok = (p == rv) or (isinstance(p, float) and isinstance(rv, (int, float)) and abs(p - rv) < 1e-12)
    st = by.setdefault(c["f"], [0, 0])
    st[0] += ok; st[1] += 1
    if not ok:
        fails.append((c, p, rv))
for f, (a, b) in sorted(by.items()):
    print(f"{f:10s} {a}/{b}")
print("TOTAL", sum(v[0] for v in by.values()), "/", len(cases))
for c, p, rv in fails[:25]:
    print("MISMATCH", json.dumps(c, ensure_ascii=False)[:200], "| py=", repr(p)[:150], "| rs=", repr(rv)[:150])
os._exit(0)
