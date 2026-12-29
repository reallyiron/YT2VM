import json, threading, time, sys
from http.server import ThreadingHTTPServer, BaseHTTPRequestHandler
VID = "AbCdEfGhIjK"
CH = "UCtestchannel1234567890A"
pending = []
reqs = []
n = [0]
lock = threading.Lock()
class H(BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _send(self, code, body, ctype="text/html"):
        b = body.encode() if isinstance(body, str) else body
        self.send_response(code); self.send_header("Content-Type", ctype); self.send_header("Content-Length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self):
        p = self.path
        reqs.append({"m": "GET", "p": p, "ua": self.headers.get("User-Agent", "")})
        if p.startswith("/embed/"):
            return self._send(200, '<script>var x = "{\\"channelId\\":\\"%s\\",\\"x\\":1}";</script>' % CH)
        if p.startswith("/watch"):
            return self._send(200, '<html>"originalViewCount":"42" "likeCount":"7" isLive</html>')
        if p.startswith("/@testchan/live"):
            return self._send(200, '<link rel="canonical" href="https://www.youtube.com/watch?v=%s">' % VID)
        if p == "/test/requests":
            return self._send(200, json.dumps(reqs), "application/json")
        self._send(404, "no")
    def do_POST(self):
        ln = int(self.headers.get("Content-Length", "0"))
        body = self.rfile.read(ln).decode()
        if self.path == "/test/push":
            with lock:
                pending.extend(json.loads(body))
            return self._send(200, "ok")
        if self.path.startswith("/youtubei/v1/live_chat/get_live_chat"):
            reqs.append({"m": "POST", "p": self.path, "body": json.loads(body)})
            with lock:
                n[0] += 1
                if n[0] == 1:
                    items = [{"id": "backlog1", "name": "OldViewer", "text": "!key a"}]
                else:
                    items = list(pending); pending.clear()
            acts = []
            for it in items:
                r = {"id": it["id"], "timestampUsec": str(int(time.time() * 1e6)), "authorName": {"simpleText": it["name"]},
                     "authorPhoto": {"thumbnails": [{"url": "https://yt3.ggpht.com/x=s32-c"}, {"url": "https://yt3.ggpht.com/ytc/%s=s64-c-k-no-rj" % it["name"]}]},
                     "message": {"runs": [{"text": it["text"]}]}}
                if it.get("badge"):
                    r["authorBadges"] = [{"liveChatAuthorBadgeRenderer": {"icon": {"iconType": it["badge"]}}}]
                acts.append({"addChatItemAction": {"item": {"liveChatTextMessageRenderer": r}}})
            resp = {"responseContext": {"visitorData": "VISITOR123"},
                    "continuationContents": {"liveChatContinuation": {"continuations": [{"timedContinuationData": {"continuation": "next-%d" % n[0], "timeoutMs": 1000}}], "actions": acts}}}
            return self._send(200, json.dumps(resp), "application/json")
        self._send(404, "no")
srv = ThreadingHTTPServer(("127.0.0.1", int(sys.argv[1])), H)
srv.serve_forever()
