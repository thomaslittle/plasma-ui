"""Verify the Blood horizontal contract at both native windows."""
from pathlib import Path
import sys
from PIL import Image
from capture import capture,read
from scene import scene

root=Path(__file__).resolve().parents[1]
out=Path(sys.argv[1]).resolve()
def exercise(snap,key):
    snap("initial")
    snap("devices",(110,29))
    key(0xff57)
    snap("end")
    key(0xff53)
    snap("wrap")
    key(0xff51)
    snap("left")
    key(0xff50)
    snap("home")
    snap("light",(55,66))
    snap("contrast",(55,66))

if "--ref" in sys.argv:
    capture(out/"blood",out/"tabs-blood",exercise)
if "--port" in sys.argv:
    with scene(root/"target/debug/plasma-gallery",out/"tabs-rust",exercise,["--root-fixture","--tabs"]):
        print(sorted(set(l for l in Path("frames").read_text().splitlines() if l.startswith("tabs "))))
    for name in "initial devices end wrap left home light contrast".split():
        a,b=[read(out/f"tabs-{side}",name) for side in ("blood","rust")]
        assert a.size==b.size==(472,334)
        assert a.getpixel((4,4))==b.getpixel((4,4)),name
        pair=Image.new("RGB",(952,334),"#666")
        pair.paste(a)
        pair.paste(b,(480,0))
        pair.save(out/f"tabs-{name}.png")
    for side in ("blood","rust"):
        def selected(name):
            # Locate the longest continuous accent line in the tab rail.
            image=read(out/f"tabs-{side}",name)
            runs=[]
            for y in range(35,46):
                start=16
                for x in range(17,267):
                    color=image.getpixel((x,y))
                    if color!=image.getpixel((x-1,y)): start=x
                    if color[2]-color[1]>35 and color[0]>40: runs.append((x-start,start))
            length,left=max(runs)
            assert length>25,(side,name,length,left)
            return left
        x=[selected(n) for n in "initial devices end wrap left home light contrast".split()]
        print(side,x)
        assert x[0]<x[1]<x[2] and x[0]==x[3]==x[5]==x[6]==x[7] and x[2]==x[4]
