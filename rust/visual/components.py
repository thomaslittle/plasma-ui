"""Exercise integrated gallery pages on an isolated display and accessibility bus."""
import json
from pathlib import Path
import sys
from PIL import ImageChops
from capture import read
from gallery import root
from scene import scene

out = Path(sys.argv[1]).resolve()
pages = {
    "badge": ("badge", (248, 160)),
    "tag": ("tag", (236, 160)),
    "kbd": ("kbd", (392, 160)),
    "buttons": ("button group", (237, 160)),
    "group": ("group box", (242, 197)),
    "details": ("description", (359, 160)),
    "collapse": ("collapsible", (257, 160)),
    "accordion": ("accordion", (246, 195)),
    "progress": ("progress", (253, 160)),
    "ratio": ("aspect", (248, 160)),
}

def exercise(snap, key):
    old = ""
    def record(name, *args):
        snap(name, *args)
        nodes = json.loads(Path("tree.json").read_text())["nodes"].values()
        data = [n["aria"] for n in nodes if n["aria"].get("role") != "Window"]
        (out / f"{name}.json").write_text(json.dumps(data, indent=2)+"\n")

    for name, (query, point) in pages.items():
        snap("filter", (103, 53))
        key(0xff57)
        for _ in old:
            key(0xff08)
        for letter in query:
            key(ord(letter))
        old = query
        record(name+"-dark", (65, 84))
        record(name+"-active", point)
        if name=="badge":
            record("overflow",point)
        if name=="tag":
            key(0xff09)
            key(0xff0d)
            record("removed")
        if name=="buttons":
            key(0xff53)
            key(0xff0d)
            record("decrement")
        if name=="accordion":
            key(0xff54)
            key(0xff0d)
            record("next-section")
        if name=="collapse":
            key(0x20)
            record("closed")
        if name=="progress":
            for _ in range(4):
                key(0xff0d)
            record("unknown")
        record(name+"-light", (844, 20))
        snap("reset-theme",(790,20))

def verify():
    def nodes(name):
        return json.loads((out/f"{name}.json").read_text())
    for name in pages:
        a,b,c=[read(out,name+"-"+state) for state in ("dark","active","light")]
        assert a.size==b.size==c.size and a.size in ((1058,800),(1060,800)),name
        assert a.getpixel((190,300))!=c.getpixel((190,300)),name
        assert ImageChops.difference(a,b).crop((210,140,1030,430)).getbbox(),name
        assert any(n.get("label")=="Copy code" for n in nodes(name+"-dark")),name
    assert any(n.get("role")=="Status" and "100" in n["label"] for n in nodes("overflow"))
    assert any(n.get("label")=="Remove Audio" for n in nodes("tag-dark"))
    assert not any(n.get("label")=="Remove Audio" for n in nodes("removed"))
    assert any(n.get("label")=="Mouse" and n.get("expanded") for n in nodes("next-section"))
    assert any(n.get("label")=="Recording options" and n.get("expanded") for n in nodes("collapse-active"))
    assert not any(n.get("expanded") for n in nodes("closed"))
    assert any(n.get("role")=="DescriptionList" for n in nodes("details-active"))
    assert any(n.get("role")=="Group" and n.get("label")=="Recording sources" for n in nodes("group-active"))
    def find(state,label):
        return next(n for n in nodes(state) if n.get("label")==label)
    assert find("group-active","Microphone")["toggled"]=="False"
    assert find("tag-active","Audio")["toggled"]=="False"
    assert find("kbd-active","Command + K")["role"]=="Group"
    assert find("details-active","Full width")
    assert "Click" in find("buttons-active","Remove")["on_action"]
    assert not find("decrement","Remove").get("on_action")
    meter=find("progress-active","Files copied")
    assert meter["numeric_value"]==1 and meter["max_numeric_value"]==4
    assert "numeric_value" not in find("unknown","Files copied")
    for state,height in (("ratio-dark",144),("ratio-active",256)):
        frame=read(out,state)
        surface=frame.getpixel((216,181))
        assert next(y for y in range(180,437) if frame.getpixel((216,y))!=surface)==180+height
    print("Ten dark, interactive and light gallery examples passed")

if "--verify" not in sys.argv:
    with scene(root/"target/debug/plasma-gallery",out,exercise,["--preview-audit"],size=(1060,800)):
        pass
verify()
