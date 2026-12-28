"""Native modal parity, invoked under the shared Blood lock."""
from pathlib import Path
import json,os,sys,time
from PIL import Image,ImageChops
from capture import capture, read
from scene import scene
out=Path(sys.argv[1]).resolve()
root=Path(__file__).resolve().parents[1]
def drive(snap,key):
    tab,esc,enter=0xff09,0xff1b,0xff0d
    snap("base")
    snap("workspace",(50,30))
    key(0xff56)
    snap("paged")
    key(0xff55)
    key(tab)
    snap("pin")
    key(tab)
    snap("back")
    key(tab)
    snap("wrapped")
    key(tab,True)
    snap("reverse")
    snap("protected",(8,130))
    key(esc)
    snap("return")
    snap("ordinary",(51,64))
    key(enter)
    snap("cancel")
    snap("danger",(53,101))
    snap("blocked",(6,120))
    snap("cancel-click",(275,198))
    snap("fresh",(53,101))
    key(tab)
    snap("accept")
    key(enter)
    snap("busy")
    time.sleep(2.25)
    snap("failed")
    key(tab)
    key(enter)
    snap("retry")
    time.sleep(2.25)
    snap("success")
    snap("light",(56,137))
    snap("compact",(51,174))
    snap("light-dialog",(54,28))
    key(esc)
    snap("light-alert",(51,92))
    key(esc)
    snap("contrast",(53,124))
    snap("contrast-alert",(50,59))
    key(esc)
    snap("contrast-dialog",(50,29))
    key(esc)
    snap("last",(50,91))
    key(tab)
    snap("last-focused")
if "--ref" in sys.argv:
    capture(out/"blood",out/"reference",drive)

def audit(snap,key):
    def record(name,*args,**kwargs):
        snap(name,*args,**kwargs)
        if name in ("workspace","back","busy","failed","last-focused"):
            tree=json.loads(Path("tree.json").read_text())
            (out/(name+".json")).write_text(json.dumps([n["aria"] for n in tree["nodes"].values()]))
    drive(record,key)
    def sample():
        pid=int(Path("pid").read_text())
        vals=Path(f"/proc/{pid}/stat").read_text().split()
        return int(vals[13])+int(vals[14]),Path("frames").read_text().count("modals ")
    time.sleep(.5)
    a=sample()
    time.sleep(2)
    b=sample()
    print("Idle 2s CPU seconds",(b[0]-a[0])/os.sysconf("SC_CLK_TCK"),"redraws",b[1]-a[1])
    assert a[1]==b[1]
if "--port" in sys.argv:
    with scene(root/"target/debug/plasma-gallery",out/"port",audit,["--root-fixture","--modals"]):
        frames=[x for x in Path("frames").read_text().splitlines() if x.startswith("modals ")]
        print("Render count",len(frames),"construction allocations",sorted(set(frames[1:])))

def panel_bounds(frame):
    bg=frame.getpixel((0,0))
    ys=[y for y in range(frame.height) if frame.getpixel((260,y))!=bg]
    # The only other pixels on this scan line are in the launcher column.
    if not ys: return None
    right=max(x for x in range(frame.width) if frame.getpixel((x,165))!=bg)+1
    return (frame.width-right,min(ys),right,max(ys)+1)

def compare():
    for ref in sorted((out/"reference").glob("*.png")):
        name=ref.stem
        a,b=[read(out/d,name) for d in ("reference","port")]
        pair=Image.new("RGB",(952,334),"#666")
        pair.paste(a)
        pair.paste(b,(480,0))
        pair.save(out/ref.name)
        print(name,panel_bounds(a),panel_bounds(b))
def verify():
    compare()
    names="""base workspace paged pin back wrapped reverse protected return ordinary cancel danger blocked cancel-click fresh accept busy failed retry success light compact light-dialog light-alert contrast contrast-alert contrast-dialog last last-focused""".split()
    for name in names:
        a,b=[read(out/d,name) for d in ("reference","port")]
        assert a.size==b.size==(472,334)
        assert panel_bounds(a)==panel_bounds(b),name
        assert a.getpixel((0,0))==b.getpixel((0,0)),name
    for d in ("reference","port"):
        def frame(name): return read(out/d,name)
        def diff(x,y,rect):
            return ImageChops.difference(frame(x),frame(y)).crop(rect).getbbox()
        for name in "base return cancel cancel-click success light compact contrast".split():
            assert panel_bounds(frame(name)) is None,(d,name)
        assert panel_bounds(frame("workspace"))==(24,10,448,324)
        def cyan(name,box):
            # Fractional button positions can blend the focus stroke.
            return sum(count for count,(r,g,b) in frame(name).crop(box).getcolors(65536)
                       if r<70 and g>155 and b>175)>15
        assert cyan("workspace",(378,24,436,56)),d
        assert cyan("danger",(245,180,315,218)),d
        assert diff("workspace","paged",(50,104,420,294))
        assert not diff("workspace","paged",(43,27,419,78))
        assert diff("back","pin",(43,89,422,301))
        # A changed body can still have keyboard focus below the viewport.
        for state in ("back", "reverse"):
            assert cyan(state,(41,273,161,309)),(d,state)
        assert not diff("workspace","wrapped",(43,90,422,300))
        assert not diff("back","reverse",(43,90,422,300))
        assert not diff("danger","blocked",(247,189,414,226))
        assert diff("accept","busy",(248,182,414,229))
        assert diff("busy","failed",(60,167,406,198))
        assert not diff("busy","retry",(60,167,406,198))
    for name in ("workspace","back","busy","failed","last-focused"):
        nodes=json.loads((out/(name+".json")).read_text())
        by_name={n.get("label"):n for n in nodes}
        if name in ("workspace","back"):
            assert by_name["Workspace"]["role"]=="Dialog"
            assert "Close" in by_name
        else:
            assert by_name["Clear sample history?"]["role"]=="AlertDialog"
            assert "Cancel" in by_name
            if name=="busy":
                assert by_name["Clearing sample history…"]["role"]=="Status"
                assert not by_name["Clear history"].get("on_action")
            elif name=="failed":
                assert by_name["History is busy. Nothing was cleared."]["role"]=="Alert"
                assert "Click" in by_name["Retry"]["on_action"]
    print(len(names),"paired modal states passed")
if "--verify" in sys.argv:verify()
elif "--compare" in sys.argv:compare()
