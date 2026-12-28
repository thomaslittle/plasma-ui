"""Compact high contrast, keyboard entry, pointer grace and focus return."""
import sys,json
from pathlib import Path
from scene import scene
from gallery import root
from capture import read
from PIL import ImageChops
out=Path(sys.argv[1]).resolve()
def exercise(snap,key):
    def record(name,*args,**kwargs):
        snap(name,*args,**kwargs)
        a=[v["aria"] for v in json.loads(Path("tree.json").read_text())["nodes"].values()]
        (out/(name+".json")).write_text(json.dumps(a,indent=2)+"\n")
    snap("contrast",(918,21))
    snap("compact",(990,21))
    old=""
    for page in ("tooltip","hover","sheet","drawer"):
        snap("filter",(94,56))
        key(0xff57)
        for _ in old:key(0xff08)
        for c in page:key(ord(c))
        old=page
        record(page+"-base",(61,82))
        if page=="tooltip":
            record("over",hover=(970,157))
            record("visible")
            key(0xff1b)
            record("latched")
            record("still")
            record("save",(970,157))
            key(0xff09)
            key(0xff09,True)
            record("key-tip")
            key(0xff1b)
            record("key-close")
        if page=="hover":
            record("card",hover=(970,157))
            record("focus-pin",(970,157))
            key(0xff0d)
            record("pinned")
            key(0xff1b)
            record("return")
            key(0xff0d)
            record("reopen")
            key(0xff1b)
        if page in ("sheet","drawer"):
            record(page+"-open",(970,179))
            key(0xff09,True)
            record(page+"-reverse")
            key(0xff09)
            record(page+"-wrap")
            if page=="drawer":
                record("drag",drag=[(400,509),(400,480),(400,408),(400,337)])
            record(page+"-outside",(180,80))
            key(0xff0d)
            record(page+"-reopen")
            key(0xff1b)
def verify():
    def nodes(name):return json.loads((out/(name+".json")).read_text())
    def dialog(name):return any(n.get("role")=="Dialog" for n in nodes(name))
    def changed(a,b,box):
        return ImageChops.difference(read(out,a),read(out,b)).crop(box).getbbox()
    box=(837,110,1016,137)
    assert changed("visible","latched",box)
    assert not changed("latched","still",box)
    assert changed("key-tip","key-close",box)
    assert any(n.get("label")=="Unpin workspace" for n in nodes("pinned"))
    assert not any(n.get("label")=="Unpin workspace" for n in nodes("return"))
    assert any(n.get("label")=="Unpin workspace" for n in nodes("reopen"))
    for page in ("sheet","drawer"):
        assert dialog(page+"-open") and dialog(page+"-reopen")
        assert not dialog(page+"-outside")
        assert changed(page+"-reverse",page+"-wrap",(0,0,1058,800))
        assert not changed(page+"-open",page+"-wrap",(0,0,1058,800))
    assert changed("drag","drawer-wrap",(80,320,680,415))
    assert read(out,"drag").getpixel((420,328))==read(out,"drawer-reverse").getpixel((420,496))==(0,229,255)
    print("Compact contrast focus, dismissal, reopening and drawer drag passed")
if "--verify" not in sys.argv:
    with scene(root/"target/debug/plasma-gallery",out,exercise,["--preview-audit"],size=(1060,800)):
        pass
verify()
