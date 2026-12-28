"""Exercise the public gallery and record the committed accessibility scene."""
import json,sys,time
from pathlib import Path
from gallery import root
from scene import scene
from capture import read
from PIL import Image,ImageChops

out=Path(sys.argv[1]).resolve()
names=("tooltip","hover","sheet","drawer","item","empty","spinner","skeleton")

def drive(snap,key):
    previous=""
    def record(name,*args,**kwargs):
        snap(name,*args,**kwargs)
        tree=json.loads(Path("tree.json").read_text())
        nodes=[a["aria"] for a in tree["nodes"].values()]
        if name in ("tooltip-dark","hover-dark","sheet-dark","drawer-dark"):
            def samples():
                return [l for l in Path("frames").read_text().splitlines() if l.startswith("surface ")]
            first=samples()
            time.sleep(1)
            print(name,first[-1],"idle redraws in 1s",len(samples())-len(first),flush=True)
        (out/(name+".json")).write_text(json.dumps(nodes,indent=2)+"\n")
    for name in names:
        snap("filter",(99,55))
        key(0xff57)
        for _ in previous:key(0xff08)
        for c in name:key(ord(c))
        previous=name
        record(name+"-base",(64,84))
        for theme in ("dark","light"):
            if theme=="light":snap("theme",(844,21))
            compact=theme=="light" and name in names[:4]
            if compact:snap("compact",(990,21))
            prefix=name+"-"+theme
            if name in ("tooltip","hover"):
                record(prefix+"-early",hover=(970,161))
                record(prefix)
                if name=="hover":
                    record(prefix+"-cross",hover=(968,172 if compact else 180))
                    record(prefix+"-inside",hover=(962,211))
                    record(prefix+"-enter",(970,161))
                    key(0xff1b)
                    record(prefix+"-return")
                    key(0xff0d)
                    record(prefix+"-focused")
                    key(0xff0d)
                    record(prefix+"-pin")
                    key(0xff0d)
                    record(prefix+"-reset")
                key(0xff1b)
                record(prefix+"-closed",hover=(180,300))
            elif name in ("sheet","drawer"):
                record(prefix,(964,179 if compact else 186))
                key(0xff09)
                key(0xff52 if name=="drawer" else 0x20)
                record(prefix+"-changed")
                if name=="sheet":
                    key(0xff09,True)
                    record(prefix+"-focused")
                    key(0xff09)
                    key(0x20)
                key(0xff1b)
                record(prefix+"-closed")
            else:
                record(prefix)
                point={"item":(296,171),"empty":(612,254),"spinner":(246,159),"skeleton":(246,159)}[name]
                record(prefix+"-changed",point)
                if name!="empty":snap("reset",point)
                else:key(0xff0d)
            if compact:snap("regular",(990,21))
        snap("reset",(794,21))

def verify():
    def nodes(state):return json.loads((out/(state+".json")).read_text())
    def diff(a,b):return ImageChops.difference(read(out,a),read(out,b)).crop((200,104,1040,760)).getbbox()
    for n in names:
        for theme in ("dark","light"):
            p=n+"-"+theme
            if n=="tooltip":
                assert diff(p,p+"-early") and diff(p,p+"-closed"),p
                assert any(a.get("description")=="Save a local copy of the mix." for a in nodes(p))
                assert not any(a.get("role")=="Tooltip" for a in nodes(p))
            elif n=="hover":
                for state in (p,p+"-cross",p+"-inside"):
                    assert any(a.get("label") in ("Pin workspace","Unpin workspace") for a in nodes(state)),state
                assert any(a.get("label")=="Unpin workspace" for a in nodes(p+"-pin")),p
                assert any(a.get("label")=="Pin workspace" for a in nodes(p+"-reset")),p
            elif n in ("sheet","drawer"):
                assert any(a.get("role")=="Dialog" for a in nodes(p)),p
                assert not any(a.get("role")=="Dialog" for a in nodes(p+"-closed")),p
                assert diff(p,p+"-changed"),p
                if n=="sheet":
                    assert any(a.get("label")=="Show peak levels" and a.get("toggled")=="True" for a in nodes(p+"-focused")),p
                else:
                    assert read(out,p).getpixel((420,448))==read(out,p+"-changed").getpixel((420,280))
                    assert read(out,p).getpixel((420,280))!=read(out,p+"-changed").getpixel((420,280))
            else:
                label={"item":"Studio","empty":"Remove profile","spinner":"Devices synced","skeleton":"Studio microphone, connected"}[n]
                assert any(a.get("label")==label and (n!="item" or a.get("toggled")=="False") for a in nodes(p+"-changed")),p
                assert diff(p,p+"-changed"),p
    print("Eight dark and light gallery pages passed")

if "--verify" not in sys.argv:
    with scene(root/"target/debug/plasma-gallery",out,drive,["--preview-audit"],size=(1060,800)):
        pass
verify()

def pairs(theme):
    from PIL import ImageDraw
    # Both renderers at native scale. Anchor each crop to its own panel.
    result=Image.new("RGB",(908,660),"#383838")
    draw=ImageDraw.Draw(result)
    for column,title in enumerate(("Blood","Rust")):
        x=column*458
        draw.text((x+10,6),title+" / "+theme,fill="white")
        y=26
        for page,b,r,w,h in [
            ("tooltip",(606,65),(824,102),206,48),
            ("hover",(556,208),(774,176),256,132),
            ("sheet",(500,0),(738,0),320,244),
            ("drawer",(0,272),(0,448),450,180)]:
            ref="card" if page=="hover" else page
            suffix="-focused" if page in ("hover","sheet") else ""
            path=(out/f"{page}-{theme}{suffix}.png" if column else
                  root.parent/"docs/screenshots/surfaces"/f"{theme}-wide-{ref}.png")
            if theme=="light":
                if page=="tooltip":b,r=(610,62),(824,98)
                if page=="hover":b,r=(560,191),(774,168)
            i,j=r if column else b
            with Image.open(path) as img:
                result.paste(img.crop((i,j,i+w,j+h)),(x,y))
            y+=h+8
    result.save(out/f"paired-{theme}.png")
for theme in ("dark","light"):pairs(theme)
