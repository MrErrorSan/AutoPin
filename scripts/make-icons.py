"""Draws the app's icons from the logo in docs/superpowers/specs/brand, with Chrome and Pillow.

    uv run --with pillow scripts/make-icons.py
"""
import io, pathlib, struct, subprocess, tempfile
from PIL import Image

root = pathlib.Path(__file__).resolve().parent.parent
brand, assets = root / "docs/superpowers/specs/brand", root / "crates/autopin-app/assets"
chrome = r"C:\Program Files\Google\Chrome\Application\chrome.exe"
sizes = [16, 20, 24, 32, 40, 48, 64, 256]
images = {}
with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
    tmp = pathlib.Path(tmp)
    jobs = [(f"icon-{n}", "logo-small" if n <= 24 else "logo", n) for n in sizes] + [("tray-32", "logo-small", 32)]
    x, tags = 0, ""
    for _, svg, n in jobs:
        tags += f'<img src="{(brand / (svg + ".svg")).as_uri()}" width="{n}" height="{n}" style="position:absolute;top:0;left:{x}px">'
        x += n
    (tmp / "sheet.html").write_text(f"<!doctype html><body>{tags}", encoding="utf-8")
    shot = tmp / "sheet.png"
    subprocess.run([chrome, "--headless=new", "--disable-gpu", f"--user-data-dir={tmp / 'p'}", "--force-device-scale-factor=1",
                    "--default-background-color=00000000", f"--window-size={max(x, 600)},400", f"--screenshot={shot}",
                    (tmp / "sheet.html").as_uri()], check=True, capture_output=True, timeout=60)
    sheet = Image.open(shot).convert("RGBA")
    x = 0
    for name, _, n in jobs:
        images[name] = sheet.crop((x, 0, x + n, n))
        x += n

def png(image):
    out = io.BytesIO()
    image.save(out, "PNG")
    return out.getvalue()

(assets / "tray-32.png").write_bytes(png(images["tray-32"]))
(assets / "app-icon-64.png").write_bytes(png(images["icon-64"]))
data = [png(images[f"icon-{n}"]) for n in sizes]
offset, head = 6 + 16 * len(sizes), struct.pack("<HHH", 0, 1, len(sizes))
for n, d in zip(sizes, data):
    head += struct.pack("<BBBBHHII", n % 256, n % 256, 0, 0, 1, 32, len(d), offset)
    offset += len(d)
(assets / "autopin.ico").write_bytes(head + b"".join(data))
