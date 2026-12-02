"""Bundles design/src into preview.html and the Figma plugin (design/figma-plugin)."""
import base64, io, json, os
from PIL import Image

ROOT = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.join(ROOT, "src")
ART_DIR = os.path.join(ROOT, "art")


def read(name):
    with open(os.path.join(SRC, name), encoding="utf-8") as f:
        return f.read()


def art_table():
    table = {}
    for name in sorted(os.listdir(ART_DIR)):
        stem, ext = os.path.splitext(name)
        if ext != ".jpg":
            continue
        im = Image.open(os.path.join(ART_DIR, name)).convert("RGB")
        limit = 1200 if stem.startswith("b") else 512
        if im.width > limit:
            im = im.resize((limit, round(im.height * limit / im.width)), Image.LANCZOS)
        buf = io.BytesIO()
        im.save(buf, "JPEG", quality=84)
        table[stem] = base64.b64encode(buf.getvalue()).decode()
    return table


def main():
    scene = "\n".join(read(n) for n in ["01-core.js", "02-icons.js", "03-components.js", "04-screens-a.js", "05-screens-b.js", "06-foundations.js", "07-settings.js", "08-custom.js", "09-scenarios.js", "10-onboarding.js"])
    art = "const ART = " + json.dumps(art_table()) + ";\n"

    preview = read("preview-template.html").replace("/*SCENE*/", art + scene + "\n" + read("10-render-html.js"))
    with open(os.path.join(ROOT, "preview.html"), "w", encoding="utf-8") as f:
        f.write(preview)

    out = os.path.join(ROOT, "figma-plugin")
    os.makedirs(out, exist_ok=True)
    with open(os.path.join(out, "code.js"), "w", encoding="utf-8") as f:
        f.write(art + scene + "\n" + read("20-render-figma.js"))
    with open(os.path.join(out, "manifest.json"), "w", encoding="utf-8") as f:
        json.dump({
            "name": "SC Desktop M3E Generator",
            "id": "sc-desktop-m3e-generator",
            "api": "1.0.0",
            "main": "code.js",
            "editorType": ["figma"],
            "documentAccess": "dynamic-page",
            "networkAccess": {"allowedDomains": ["none"]},
        }, f, indent=2)
    print("preview", os.path.getsize(os.path.join(ROOT, "preview.html")) // 1024, "KB; plugin",
          os.path.getsize(os.path.join(out, "code.js")) // 1024, "KB")


main()
