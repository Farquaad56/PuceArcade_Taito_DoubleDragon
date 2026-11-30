# Contrôle des cartes (usage : python scripts/check_cards.py).
import fnmatch, json, pathlib, re, sys
root = pathlib.Path(__file__).resolve().parent.parent
cards = json.loads((root / "tasks/board.json").read_text(encoding="utf-8"))
errors, created, seen, sessions = [], [], set(), []

def made_earlier(path):
    return any(fnmatch.fnmatch(path, pattern) for pattern in created)

for card in cards:
    cid = card["id"]
    text = (root / card["file"]).read_text(encoding="utf-8")
    for dep in card["deps"]:
        if dep not in seen:
            errors.append(f"{cid} : dépendance {dep} absente ou placée après")
    seen.add(cid)
    m = re.search(r"session ≈ (\d+)k", text)
    if not m or int(m.group(1)) > 60:
        errors.append(f"{cid} : budget de session absent ou supérieur à 60k")
    else:
        sessions.append(int(m.group(1)))
    m = re.search(r"code ≈ (\d+) lignes", text)
    if not m or int(m.group(1)) > 250:
        errors.append(f"{cid} : plus de 250 lignes de code")
    subs = text.split("## Sous-tâches", 1)[1].split("\n## ", 1)[0]
    if not 1 <= len(re.findall(r"^\d+\. \[ \]", subs, re.M)) <= 4:
        errors.append(f"{cid} : il faut 1 à 4 sous-tâches")
    section = text.split("## À lire", 1)[1].split("\n## ", 1)[0]
    for line in section.splitlines()[1:]:
        if not line.startswith("- "):
            continue
        m = re.match(r"- (\S+) \((.+)\)$", line)
        if not m:
            errors.append(f"{cid} : ligne illisible : {line}")
            continue
        path, info = m.groups()
        file = root / path
        if "carte précédente" in info:
            if not made_earlier(path) and not file.exists():
                errors.append(f"{cid} : {path} n'est créé par aucune carte précédente")
            continue
        if not file.is_file():
            if not made_earlier(path):
                errors.append(f"{cid} : {path} introuvable")
            continue
        count = len(file.read_text(encoding="utf-8", errors="replace").splitlines())
        r = re.match(r"lignes (\d+)-(\d+)", info)
        if r:
            a, b = map(int, r.groups())
            if not 1 <= a <= b <= count:
                errors.append(f"{cid} : plage {a}-{b} hors de {path} ({count} lignes)")
        elif count > 400:
            errors.append(f"{cid} : {path} ({count} lignes) doit être lu par plages")
    files = text.split("## Fichiers à créer / modifier", 1)[1].split("\n## ", 1)[0]
    for line in files.splitlines():
        if line.startswith("- "):
            created.append(line[2:].split(" (")[0])

for e in errors:
    print(e)
if errors:
    sys.exit(1)
print(f"{len(cards)} cartes correctes ; session estimée max {max(sessions)}k, moyenne {sum(sessions) // len(sessions)}k")
