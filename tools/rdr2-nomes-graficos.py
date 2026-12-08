"""Confirma os nomes das linhas da aba Gráficos pelo RDR2 de PC e reescreve FIELD_TEXTS.

Precisa de um dump de memória do RDR2 rodando: Gerenciador de Tarefas, botão direito em RDR2.exe e
"Criar arquivo de despejo", com o jogo no menu principal ou depois. Com o dump, o openrage deriva as
chaves dos arquivos .rpf do RDR2, extrai as árvores de configurações
(platform:/data/ui/settings/settingsInit/*.ymt) e os textos em inglês e em português.

Uso:
    python -I tools\\rdr2-nomes-graficos.py --dump C:\\caminho\\RDR2.DMP
        [--rdr2 "D:\\SteamLibrary\\steamapps\\common\\Red Dead Redemption 2"]
        [--openrage D:\\dev\\GTA6\\OpenVI\\target\\release\\openrage.exe]
        [--write]

Sem --write, só imprime o relatório: cada campo do bloco do GTA VI com o ajuste do RDR2 deduzido, o nome
e a descrição achados nos textos do RDR2 (en/pt), e os itens do RDR2 que não casaram com nenhum campo.
Com --write, reescreve o trecho entre "// BEGIN FIELD_TEXTS" e "// END FIELD_TEXTS" de
crates\\larp-hle\\src\\graphicsmenu.rs. Os campos cujo item do RDR2 foi achado deixam de ser "(inferido)".
Os que não casaram ficam como estão. Nada é compilado.

O casamento campo -> ajuste do RDR2 vem de RDR2_SETTING abaixo (a ordem alfabética dos nomes nas partes
do bloco, ver docs\\graficos-menu.md, etapas 3 e 4). O script confirma que o ajuste existe na árvore do RDR2
e pega os textos dele.
"""

import argparse
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
SOURCE = os.path.join(HERE, "..", "crates", "larp-hle", "src", "graphicsmenu.rs")

# Campo do bloco de settings do GTA VI -> nome do ajuste no RDR2 (system.xml / settingsInit).
# None: nenhum ajuste do RDR2 cai nesse lugar (o script lista candidatos).
RDR2_SETTING = {
    # Nomes reais do GTA VI (estruturas do parser do bloco: graphics 0x299f3ebe, advancedGraphics 0x66dc3753,
    # video 0xb8861789); aqui o nome do ajuste equivalente no RDR2, para os textos.
    0x494: "ambientLightingQuality",
    0x498: "anisotropicFiltering",
    0x510: "fsr2Sharpen",  # GTA VI: fsrSharpen
    0x578: "particleLightingQuality",
    0x598: "scatteringVolumeQuality",
    0x5BC: None,  # membro 0xdcfd7006: nome não achado
    0x5C0: "terrainShadowQuality",
    0x5E4: "volumetricsRaymarchQuality",
    0x5FC: "waterReflectionQuality",
    0x600: "waterRefractionQuality",
    0x644: "adapterIndex",
    0x648: "outputIndex",
    0x65C: "tripleBuffered",
}


def joaat(text):
    h = 0
    for b in text.lower().encode():
        h = (h + b) & 0xFFFFFFFF
        h = (h + (h << 10)) & 0xFFFFFFFF
        h ^= h >> 6
    h = (h + (h << 3)) & 0xFFFFFFFF
    h ^= h >> 11
    return (h + (h << 15)) & 0xFFFFFFFF


def run(openrage, game, *args, check=True):
    cmd = [openrage, "--game", game, *args]
    r = subprocess.run(cmd, capture_output=True, text=True, encoding="utf-8", errors="replace")
    if check and r.returncode != 0:
        sys.exit(f"falhou: {' '.join(cmd)}\n{r.stderr.strip()}")
    return r.stdout


def settings_items(openrage, game):
    """Os itens das árvores de configurações do RDR2: id, chave do rótulo e da descrição, tipo.

    Os arquivos do RDR2 (RPF8) só têm hash nos nomes; `openrage rdr2-names` os acha (uma vez, ~10 min) e então
    `ls` mostra data_0.rpf/data/ui/settings/*.ymt e system/systemsettings.ymt (o `find` não lê RPF8).
    """
    paths = []
    for folder in ("data_0.rpf/data/ui/settings", "data_0.rpf/data/ui/settings/system"):
        listing = run(openrage, game, "ls", folder, check=False)
        for line in listing.splitlines():
            name = line.split()[-1] if line.split() else ""
            if name.endswith(".ymt"):
                paths.append(f"{folder}/{name}")
    if not paths:
        sys.exit("nenhum .ymt em data_0.rpf/data/ui/settings: rode antes `openrage rdr2-names <pasta do RDR2>`")
    items = []
    for path in paths:
        xml = run(openrage, game, "xml", path, check=False)
        for m in re.finditer(r'<Item type="(rage__fwuiSettingsItemInfo_\w+)">(.*?)</Item>', xml, re.S):
            kind, body = m.group(1), m.group(2)
            fields = dict(re.findall(r"<(\w+)>([^<]*)</\1>", body))
            fields.update({k: v for k, v in re.findall(r'<(\w+) value="([^"]*)"\s*/>', body)})
            items.append({
                "file": path,
                "type": kind,
                "name": fields.get("id", ""),
                "label": fields.get("displayName", ""),
                "desc": fields.get("description", ""),
                "fields": fields,
            })
    return items


def text_of(openrage, game, key, lang):
    """O texto de uma chave (nome ou hash) no banco de textos do RDR2, pelo índice do openrage."""
    if not key:
        return None
    q = key if key.lower().startswith("0x") else f"0x{joaat(key):08X}"
    out = run(openrage, game, "search", "--lang", lang, "-n", "3", q, check=False)
    for line in out.splitlines():
        m = re.match(r"\s*└\s*0x[0-9A-F]{8}\s+(.+)$", line)
        if m:
            return m.group(1).strip()
    return None


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--dump", required=True)
    ap.add_argument("--rdr2", default=r"D:\SteamLibrary\steamapps\common\Red Dead Redemption 2")
    ap.add_argument("--openrage", default=r"D:\dev\GTA6\OpenVI\target\release\openrage.exe")
    ap.add_argument("--write", action="store_true")
    a = ap.parse_args()

    # 1. Chaves dos .rpf do RDR2 a partir do dump, e o índice de busca (textos).
    r = subprocess.run([a.openrage, "rdr2-keys", a.rdr2, "--dump", a.dump], capture_output=True, text=True)
    print(r.stdout.strip() or r.stderr.strip())
    if r.returncode != 0:
        sys.exit("as chaves do RDR2 não saíram do dump: tire o dump com o jogo rodando (menu principal ou depois)")
    run(a.openrage, a.rdr2, "index")

    # 2. Itens das árvores de configurações.
    items = settings_items(a.openrage, a.rdr2)
    by_name = {i["name"].lower(): i for i in items if i["name"]}
    print(f"{len(items)} itens nas árvores settingsInit")

    # 3. Campo a campo.
    rows = {}
    for field, setting in RDR2_SETTING.items():
        item = by_name.get(setting.lower()) if setting else None
        if not item:
            print(f"+{field:#x}: {setting or '(sem par)'} -> não achado na árvore do RDR2: fica como está")
            continue
        en = text_of(a.openrage, a.rdr2, item["label"], "american")
        pt = text_of(a.openrage, a.rdr2, item["label"], "brazilian")
        en_d = text_of(a.openrage, a.rdr2, item["desc"], "american")
        pt_d = text_of(a.openrage, a.rdr2, item["desc"], "brazilian")
        print(f"+{field:#x}: {setting} ({item['type']}) -> {en!r} / {pt!r}")
        if en and pt:
            rows[field] = (en, pt, en_d or "", pt_d or "")

    # Itens do RDR2 de gráficos sem campo (para decidir os "sem par" à mão).
    known = {s.lower() for s in RDR2_SETTING.values() if s}
    print("\nItens do RDR2 sem campo do GTA VI casado:")
    for i in items:
        if i["name"] and i["name"].lower() not in known:
            print(f"  {i['name']} ({i['type']}) rótulo={i['label']} arquivo={i['file']}")

    if not a.write:
        return
    src = open(SOURCE, encoding="utf-8", newline="").read()
    begin = src.index("// BEGIN FIELD_TEXTS")
    end = src.index("// END FIELD_TEXTS")
    block = src[begin:end]

    def esc(t):
        return t.replace("\\", "\\\\").replace('"', '\\"')

    changed = 0
    for field, (en, pt, en_d, pt_d) in rows.items():
        m = re.search(r"\(0x%x,.*?\),\n" % field, block, re.S)
        if not m:
            continue
        new = f'(0x{field:x}, "{esc(en)}", "{esc(pt)}",\n        "{esc(en_d)}",\n        "{esc(pt_d)}"),\n'
        block = block[: m.start()] + new + block[m.end():]
        changed += 1
    open(SOURCE, "w", encoding="utf-8", newline="").write(src[:begin] + block + src[end:])
    print(f"\n{changed} linhas de FIELD_TEXTS reescritas em {SOURCE} (recompilar e regenerar o patch)")


if __name__ == "__main__":
    main()
