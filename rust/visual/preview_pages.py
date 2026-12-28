"""Private native gallery exercise for descriptive surfaces and tab modes."""
from gallery import capture,root
from capture import read
from PIL import ImageChops
import sys,json,time,os
from scene import scene
from pathlib import Path
folder=Path(sys.argv[1]).resolve()/"gallery"

def exercise(snap,key):
    previous=""
    def page(query):
        nonlocal previous
        snap("filter-"+query,(100,55))
        key(0xff57)
        for _ in previous:key(0xff08)
        for c in query:key(ord(c))
        previous=query
        snap(query,(62,84))
    page("tooltip")
    snap("before",hover=(968,159))
    snap("shown")
    key(0xff1b)
    snap("dismiss")
    snap("away",hover=(190,290))
    snap("tip-focus",(968,159))
    key(0xff1b)
    snap("tip-close")
    key(0xff09)
    snap("tip-out")
    key(0xff09,True)
    snap("tip-keyboard")
    page("hover")
    snap("card-open",hover=(967,159))
    snap("card-inside",hover=(965,209))
    snap("card-away",hover=(185,296))
    snap("card-click",(969,159))
    key(0xff09)
    snap("card-out")
    key(0xff09,True)
    # Pin is the last focus stop. Reverse from the filter via Copy code to Studio.
    snap("card-copy")
    key(0xff09,True)
    snap("card-keyboard")
    key(0xff1b)
    snap("card-dismiss")
    snap("light",(838,23))
    snap("card-light",hover=(968,159))
    snap("light-away",hover=(185,296))
    page("tabs")
    snap("tab-hit",(247,159))
    key(0xff09)
    snap("tab-stop")
    key(0x20)
    snap("tab-vertical-key")
    key(0x20)
    snap("manual",(320,218))
    snap("first",(244,160))
    key(0xff53)
    snap("roved")
    key(0xff0d)
    snap("activated")
    snap("vertical",(247,214))
    snap("first-vertical",(247,160))
    key(0xff52)
    key(0xff0d)
    snap("last-vertical")

def verify():
    def change(a,b,rect):
        return ImageChops.difference(read(folder,a),read(folder,b)).crop(rect).getbbox()
    tip=(836,113,1017,137)
    card=(795,192,1015,243)
    assert not change("before","dismiss",tip)
    assert change("before","shown",tip)
    assert change("tip-out","tip-keyboard",tip)
    assert change("card-keyboard","card-dismiss",card)
    assert change("tab-stop","tab-vertical-key",(225,185,284,200))
    assert not change("tip-focus","tip-close",tip)
    assert change("card-open","card-away",card)
    assert not change("card-open","card-inside",card)
    assert change("card-light","light-away",card)
    area=(215,179,408,200)
    assert not change("first","roved",area)
    assert change("roved","activated",area)
    assert change("first-vertical","last-vertical",(215,239,408,256))
    print("Preview delay, Escape, keyboard focus, crossing, themes and manual tab activation passed")
def audit(snap,key):
    def record(name,*args,**kwargs):
        snap(name,*args,**kwargs)
        if name in ("shown","card-inside","activated","last-vertical"):
            nodes=[v["aria"] for v in json.loads(Path("tree.json").read_text())["nodes"].values()]
            keep=[n for n in nodes if n["role"] in ("TabList","Tab","TabPanel","Tooltip") or n.get("label") in ("Studio","Save","Pin workspace")]
            (folder/(name+".json")).write_text(json.dumps(keep,indent=2)+"\n")
            if name=="shown":
                button=next(n for n in keep if n["role"]=="Button")
                assert button["description"]=="Save a local copy of the mix."
                assert not any(n["role"]=="Tooltip" for n in keep)
            elif name=="card-inside":
                assert any(n["role"]=="Group" and n["label"]=="Studio" for n in keep)
                assert any(n.get("description") for n in keep)
            else:
                label,axis=("Devices","Horizontal") if name=="activated" else ("Accounts","Vertical")
                assert [n["label"] for n in keep if n["role"]=="Tab" and n["selected"]]==[label]
                assert any(n["role"]=="TabList" and n["orientation"]==axis for n in keep)
                assert any(n["role"]=="TabPanel" and n["label"]==label for n in keep)
            pid=int(Path("pid").read_text())
            def sample():
                stat=Path(f"/proc/{pid}/stat").read_text().split()
                return int(stat[13])+int(stat[14]),Path("frames").read_text().count("gallery-render ")
            time.sleep(.3)
            a=sample()
            time.sleep(1)
            b=sample()
            assert a[1]==b[1],name
            print(name,"1s CPU",(b[0]-a[0])/os.sysconf("SC_CLK_TCK"),"redraws",b[1]-a[1])
    exercise(record,key)
if "--audit" in sys.argv:
    with scene(root/"target/debug/plasma-gallery",folder,audit,["--preview-audit"],size=(1060,800)):
        pass
elif "--verify" not in sys.argv:
    capture(root/"target/debug/plasma-gallery",folder,exercise,(1060,800))
verify()
