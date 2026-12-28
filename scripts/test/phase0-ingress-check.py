"""Verify the isolated P0-007 Caddy stack with its own public root."""
import json
import pathlib
import secrets
import ssl
import urllib.error
import urllib.request

root = pathlib.Path.cwd()
ca = root / ".local/phase0-ingress-smoke/caddy-data/caddy/pki/authorities/local/root.crt"
context = ssl.create_default_context(cafile=str(ca))
base = "https://localhost:9443"
opener = urllib.request.build_opener(urllib.request.ProxyHandler({}), urllib.request.HTTPSHandler(context=context))

def request(path, method="GET", body=None):
    req = urllib.request.Request(
        base + path,
        method=method,
        data=None if body is None else json.dumps(body).encode(),
        headers={} if body is None else {"Content-Type": "application/json"},
    )
    try:
        with opener.open(req, timeout=8) as response:
            return response.status, response.headers.get("Content-Type", ""), response.read().decode()
    except urllib.error.HTTPError as error:
        return error.code, error.headers.get("Content-Type", ""), error.read().decode()

status, content_type, page = request("/intake")
assert status == 200 and "text/html" in content_type and "<html" in page.lower()
print("PASS verified Caddy GET /intake serves HTML")
raw = "ingress-" + secrets.token_hex(6) + "@example.org"
status, content_type, body = request("/intake", "POST", {
    "display_name": "Synthetic Ingress Probe",
    "programme": "Sample",
    "source": "test",
    "email": raw,
    "consent_channels": ["email"],
})
assert status == 201 and "application/json" in content_type, (status, content_type, body[:100])
lead = json.loads(body)
assert lead["masked_email"] and lead["owner_id"] and raw not in body
print("PASS verified Caddy POST /intake returns allocated, masked synthetic lead")
status, _, _ = request("/api/leads")
assert status == 401, status
print("PASS verified Caddy staff route remains denied without actor context")
