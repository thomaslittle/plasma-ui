"""Controlled Settings portal, real gallery windows and external assistive input."""
import contextlib
import ctypes
import json
import mmap
import os
from pathlib import Path
import struct
import subprocess as sp
import sys
import tempfile
import time
import gi
from PIL import ImageGrab

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi, Gio, GLib

home = Path.home()
assert __debug__ and os.environ["PLASMA_PRIVATE_XVFB"] == os.environ["PLASMA_PRIVATE_ATSPI"] == "1"
assert not os.getenv("WAYLAND_DISPLAY") and os.environ["XDG_CONFIG_HOME"] == str(home/"config")
assert str(home) in os.environ["DBUS_SESSION_BUS_ADDRESS"]
path = home/"config/plasma-ui-gallery/appearance"
out = Path("docs/screenshots/theme")
plain = Path("build/native/plain")
reader = Path("build/native/accessible")
counts = struct.Struct("=6Q")
dark, light, high = (11,11,11), (244,245,247), (0,0,0)
context = GLib.MainContext.default()


def drain(seconds):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        while context.iteration(False):
            pass
        time.sleep(.005)


def until(fn, name):
    end = time.monotonic() + 8
    while time.monotonic() < end:
        drain(.025)
        result = fn()
        if result:
            return result
    raise AssertionError(name)


def control(*args):
    sp.run([home/"control", "Plasma UI", *map(str,args)], check=True)
    drain(.18)


def grab(box):
    return ImageGrab.grab(bbox=box,xdisplay=os.environ["DISPLAY"])


def expect(color):
    until(lambda: grab((1,1,2,2)).getpixel((0,0))[:3] == color, f"Expected {color}")


@contextlib.contextmanager
def launch(exe):
    with tempfile.TemporaryFile() as f:
        f.truncate(counts.size)
        with mmap.mmap(f.fileno(), counts.size) as mem:
            def stats():
                return counts.unpack(mem)
            env = dict(os.environ,LD_PRELOAD=str(home/"count.so"),PLASMA_IDLE_FD=str(f.fileno()))
            start = time.monotonic_ns()
            p = sp.Popen([exe],env=env,pass_fds=(f.fileno(),))
            try:
                while not stats()[0]:
                    assert p.poll() is None and time.monotonic_ns()-start < 10_000_000_000
                    time.sleep(.001)
                yield p, stats, (time.monotonic_ns()-start)/1e6
                control()
                assert p.wait(timeout=6) == 0
                assert not stats()[1]
            finally:
                if p.poll() is None:
                    p.kill()
                    p.wait()


def measure(exe, name, run, probe=None):
    path.unlink(missing_ok=True)
    if name == "system":
        path.parent.mkdir(parents=True,exist_ok=True)
        path.write_bytes(b"1300\n")
    with launch(exe) as (proc, stats, startup):
        drain(1.2)
        expect(light if name == "system" else dark)
        if probe:
            edits = probe(sys.modules[__name__])
            drain(.45)
        clock = ctypes.c_int()
        assert ctypes.CDLL(None).clock_getcpuclockid(proc.pid,ctypes.byref(clock)) == 0
        stat = Path('/proc')/str(proc.pid)/'status'
        def sample():
            return (time.monotonic_ns(),time.clock_gettime_ns(clock.value),*stats())
        before = sample()
        time.sleep(5)
        ns,cpu,frames,failed,wakes,expired,calls,size,*_ = [b-a for a,b in zip(before,sample())]
        rss = int(stat.read_text().split('VmRSS:')[1].split()[0])
        assert frames == failed == 0 and 0 < wakes <= 4, (frames,failed,wakes)
        update = {}
        if name != "system":
            if not probe:
                # Warm both manual modes and include persistence in process CPU.
                control(625,98)
                control("Right")
                expect(light)
                control("Left")
                expect(dark)

                def edits():
                    for key, color in [("Right",light),("Left",dark)]:
                        sp.run([home/"control","Plasma UI",key],check=True)
                        expect(color)
            before = sample()
            for _ in range(10):
                edits()
            drain(.15)
            _,ticks,changed,errors,_,_,allocs,amount,*timing = [b-a for a,b in zip(before,sample())]
            assert changed >= 20 and not errors
            update = dict(changes=20,cpu_us_per_change=round(ticks/20000,2),edit_frames=changed,
                          edit_allocs=allocs,edit_bytes=amount)
            if timing:
                assert 0 < timing[0] <= ticks
                update["present_us_per_change"] = round(timing[0]/20000,2)
        print(json.dumps(dict(**update, name=name, run=run, startup_ms=round(startup,3), rss_kib=rss,
              seconds=round(ns/1e9,5), cpu_pct=round(100*cpu/ns,5), presents=frames, failed=failed,
              wakes=wakes, timeouts=expired, allocs=calls, bytes=size)))


def children(obj):
    for i in range(obj.get_child_count()):
        item = obj.get_child_at_index(i)
        if item:
            yield item


def tree(obj):
    yield obj
    for child in children(obj):
        yield from tree(child)


def app():
    return next((x for x in children(Atspi.get_desktop(0)) if x.get_name() == "Plasma UI"), None)


def setting(root, name):
    return next((x for x in tree(root) if x.get_name() == name
                 and x.get_role() in (Atspi.Role.PUSH_BUTTON, Atspi.Role.TOGGLE_BUTTON)),None)


def active(root, name):
    nodes = [x for x in tree(root) if x.get_state_set().contains(Atspi.StateType.FOCUSED)]
    assert len(nodes) == 1 and nodes[0].get_name() == name, [x.get_name() for x in nodes]
    assert nodes[0].get_state_set().contains(Atspi.StateType.SELECTED)


class Desktop:
    name = "org.freedesktop.portal.Desktop"
    obj = "/org/freedesktop/portal/desktop"
    iface = "org.freedesktop.portal.Settings"
    ns = "org.freedesktop.appearance"

    def __init__(self):
        self.reads = 0
        self.values = {"color-scheme": 2, "contrast": 0}
        self.conn = Gio.bus_get_sync(Gio.BusType.SESSION)
        meta = Gio.DBusNodeInfo.new_for_xml(f"""<node><interface name="{self.iface}">
          <method name="ReadAll"><arg type="as" direction="in"/>
          <arg type="a{{sa{{sv}}}}" direction="out"/></method></interface></node>""")
        register = getattr(self.conn, "register_object_with_closures2", self.conn.register_object)
        register(self.obj,meta.interfaces[0],self.read)
        self.own(True)

    def own(self, start):
        result, = self.conn.call_sync("org.freedesktop.DBus","/org/freedesktop/DBus",
            "org.freedesktop.DBus","RequestName" if start else "ReleaseName",
            GLib.Variant("(su)",(self.name,4)) if start else GLib.Variant("(s)",(self.name,)),
            None,Gio.DBusCallFlags.NONE,3000).unpack()
        assert result == 1

    def read(self,conn,sender,path,iface,method,params,invocation):
        assert method == "ReadAll" and params.unpack() == ([self.ns],)
        self.reads += 1
        values = {"accent-color": GLib.Variant("(ddd)",(.2,.3,.4))}
        values.update({k:GLib.Variant("u",v) for k,v in self.values.items()})
        invocation.return_value(GLib.Variant("(a{sa{sv}})",({self.ns:values},)))

    def set(self,key,n):
        self.values[key] = n
        self.conn.emit_signal(None,self.obj,self.iface,"SettingChanged",
            GLib.Variant("(ssv)",(self.ns,key,GLib.Variant("u",n))))
        self.conn.flush_sync(None)


def verify():
    Atspi.init()
    desktop = Desktop()
    with launch(reader) as (_,stats,_):
        root = until(app,"reader registration")
        until(lambda: setting(root,"System"),"System control")
        expect(dark)
        assert not path.exists() and not desktop.reads
        control(779,20)
        control("Tab")
        control("space")
        expect(light)
        active(root,"System")
        assert path.read_bytes() == b'1300\n' and desktop.reads == 1
        stamp = path.stat().st_mtime_ns
        drain(.3)
        n = stats()[0]
        for _ in range(10):
            desktop.set("color-scheme",2)
        desktop.set("reduced-motion",1)
        drain(.45)
        assert stats()[0] == n, (n,stats())
        desktop.set("contrast",1)
        expect(high)
        active(root,"System")
        desktop.set("contrast",0)
        expect(light)
        desktop.set("color-scheme",1)
        expect(dark)
        desktop.set("color-scheme",2)
        expect(light)
        assert path.stat().st_mtime_ns == stamp
        desktop.own(False)
        expect(dark)
        desktop.own(True)
        expect(light)
        active(root,"System")
        print("System selection, live light/dark/contrast, duplicate suppression, owner loss and reconnect passed")
        control("Right")
        expect(dark)
        active(root,"Dark")
        desktop.set("color-scheme",2)
        drain(.2)
        expect(dark)
        control(664,434)
        control("Left")
        active(root,"Light")
        assert path.read_bytes() == b'1000\n'
        expect(dark)
        scoped = grab((0,0,820,486))
        assert scoped.getpixel((200,430))[:3] == light
        scoped.save(out/"scoped.png")
        control(734,146)
        control(764,194)
        assert path.read_bytes() == b'1021\n', path.read_bytes()
        control(584,92)
        expect(light)
        assert path.read_bytes() == b'1321\n', path.read_bytes()
        active(root,"System")
        print("Manual mode, local override, accent, compact and preference write passed")
    until(lambda: not app(),"close")
    with launch(reader) as (_,stats,_):
        root = until(app,"new reader")
        expect(light)
        until(lambda: setting(root,"Compact"),"restored compact")
        for name in ["Mint","Compact","System","Inherit"]:
            assert setting(root,name).get_state_set().contains(Atspi.StateType.SELECTED), name
        control("narrow")
        control(430,20)
        control("Tab")
        control("space")
        expect(light)
        active(root,"System")
        desktop.set("contrast",1)
        expect(high)
        active(root,"System")
        desktop.set("contrast",0)
        expect(light)
        grab((0,0,480,470)).save(out/"narrow.png")
        print("Fresh process restored saved settings, cleared the preview and retained narrow focus")
    path.write_text("9999\n")
    with launch(plain) as _:
        expect(dark)
        control(681,101)
        expect(light)
        assert path.read_bytes() == b'1100\n'
    with launch(plain) as _:
        expect(light)
    path.unlink()
    path.mkdir()
    with launch(plain) as _:
        expect(dark)
        control(681,101)
        expect(light)
        assert path.is_dir()
    print("Invalid preferences, regular launcher restore and failed storage fallback passed")
    Atspi.exit()


def verify_tokens():
    target = out.parent/"tokens"
    target.mkdir(exist_ok=True)
    Atspi.init()
    for name, code, color in [("dark",1000,dark),("light",1101,light),("contrast",1200,high)]:
        path.parent.mkdir(parents=True,exist_ok=True)
        path.write_text(f"{code}\n")
        with launch(reader) as (_,stats,_):
            expect(color)
            root = until(app,"registration")
            def button(label):
                return until(lambda: setting(root,label),label)
            def state(label,flag):
                return button(label).get_state_set().contains(flag)
            def click(label):
                r = Atspi.Component.get_extents(button(label),Atspi.CoordType.WINDOW)
                control(r.x+r.width//2,r.y+r.height//2)
            click("Theme tokens")
            for label in ("Theme tokens", "Mute inherited", "Mute local", "Arm local"):
                assert button(label).get_role() == Atspi.Role.TOGGLE_BUTTON
            assert state("Theme tokens",Atspi.StateType.PRESSED)
            assert state("Mute inherited",Atspi.StateType.PRESSED)
            assert not state("Arm local",Atspi.StateType.ENABLED)
            click("Inherit")
            control("Right")
            active(root,"Square")
            if name == "light":
                grab((0,0,820,486)).save(target/"light.png")
            control("Right")
            active(root,"Soft")
            if name == "dark":
                grab((0,0,820,486)).save(target/"dark.png")
            control("Tab")
            control("space")
            assert not state("Mute inherited",Atspi.StateType.PRESSED)
            assert state("Mute local",Atspi.StateType.PRESSED)
            control("Tab")
            control("Tab")
            assert any(x.get_name()=="Clear" and x.get_state_set().contains(Atspi.StateType.FOCUSED) for x in tree(root))
            control("Tab")
            assert state("Mute local",Atspi.StateType.FOCUSED)
            control("narrow")
            assert state("Mute local",Atspi.StateType.FOCUSED)
            for label in ("Mute inherited","Mute local","Arm local","Soft"):
                r = Atspi.Component.get_extents(button(label),Atspi.CoordType.WINDOW)
                assert r.width>0 and r.height>0 and r.y+r.height<=448 and r.x+r.width<=480, (label,r.x,r.y,r.width,r.height)
            grab((0,0,480,470)).save(target/f"narrow-{name}.png")
            control("space")
            assert not state("Mute local",Atspi.StateType.PRESSED)
            drain(.5)
            before = stats()
            time.sleep(3)
            diff = [b-a for a,b in zip(before,stats())]
            print(name,"private token demo idle 3s presents, failures, wakes, timeouts, calls, bytes",diff)
            assert diff[0] == diff[1] == 0
            click("Reset")
            assert state("Inherit",Atspi.StateType.SELECTED)
            assert path.read_text() == f"{code}\n"
            click("Theme tokens")
            assert not state("Theme tokens",Atspi.StateType.PRESSED)
            assert state("Compact" if code%10 else "Default", Atspi.StateType.SELECTED)
        until(lambda: not app(),"close")
    Atspi.exit()


if sys.argv[1:2] in (["--root"], ["--slot"]):
    import root
    counts = struct.Struct("=7Q")
    root.verify(sys.modules[__name__], *sys.argv[2:], slot=sys.argv[1] == "--slot")
elif sys.argv[1:2] in (["--portal-dark"], ["--portal-light"], ["--layer-dark"], ["--layer-light"], ["--stack-dark"], ["--stack-light"], ["--placement-dark"], ["--placement-light"], ["--popup-dark"], ["--popup-light"], ["--popover-dark"], ["--popover-light"], ["--dialog-dark"], ["--dialog-light"], ["--alert-dark"], ["--alert-light"]):
    import portal
    counts = struct.Struct("=7Q")
    portal.verify(sys.modules[__name__], sys.argv[1].split("-")[-1], *sys.argv[2:],
                  layer=sys.argv[1].startswith("--layer-"), stack=sys.argv[1].startswith("--stack-"),
                  placement=sys.argv[1].startswith(("--placement-", "--popup-")),
                  popup=sys.argv[1].startswith(("--popup-", "--popover-", "--dialog-", "--alert-")),
                  popover=sys.argv[1].startswith("--popover-"), dialog=sys.argv[1].startswith("--dialog-"),
                  alert=sys.argv[1].startswith("--alert-"))
elif sys.argv[1:2] in (["--toggle-dark"], ["--toggle-light"]):
    import toggle
    counts = struct.Struct("=7Q")
    toggle.verify(sys.modules[__name__], *sys.argv[2:], theme=sys.argv[1].split("-")[-1])
elif sys.argv[1:2] == ["--alert-speech"]:
    import alert
    alert.speech(sys.modules[__name__])
elif sys.argv[1:2] == ["--dialog-speech"]:
    import dialog
    dialog.speech(sys.modules[__name__])
elif sys.argv[1:2] == ["--popover-speech"]:
    import popover
    popover.speech(sys.modules[__name__])
elif sys.argv[1:2] == ["--popup-speech"]:
    import placement
    placement.speech(sys.modules[__name__])
elif sys.argv[1:2] == ["--stack-speech"]:
    import stack
    stack.speech(sys.modules[__name__])
elif sys.argv[1:2] and sys.argv[1] in ("--number-dark", "--number-light", "--number-contrast", "--number-speech"):
    import number
    mode = sys.argv[1].split("-")[-1]
    if mode != "speech":
        counts = struct.Struct("=7Q")
    number.verify(sys.modules[__name__], mode)
elif sys.argv[1:2] and sys.argv[1] in ("--inputs-dark", "--inputs-light", "--inputs-contrast", "--inputs-speech"):
    import inputs
    mode = sys.argv[1].split("-")[-1]
    if mode != "speech":
        counts = struct.Struct("=7Q")
    inputs.verify(sys.modules[__name__], mode)
elif sys.argv[1:2] and sys.argv[1] in ("--loading-dark", "--loading-light", "--loading-contrast", "--loading-speech"):
    import loading
    mode = sys.argv[1].split("-")[-1]
    if mode != "speech":
        counts = struct.Struct("=7Q")
    loading.verify(sys.modules[__name__], mode)
elif sys.argv[1:2] and sys.argv[1] in ("--content-dark", "--content-light", "--content-contrast", "--content-speech"):
    import content
    mode = sys.argv[1].split("-")[-1]
    if mode != "speech":
        counts = struct.Struct("=7Q")
    content.verify(sys.modules[__name__], mode)
elif sys.argv[1:2] in (["--labels"], ["--labels-speech"]):
    import labels
    if sys.argv[1] == "--labels":
        counts = struct.Struct("=7Q")
    labels.verify(sys.modules[__name__], sys.argv[1] == "--labels-speech")
elif sys.argv[1:2] in (["--media"], ["--media-speech"]):
    import media
    if sys.argv[1] == "--media":
        counts = struct.Struct("=7Q")
    media.verify(sys.modules[__name__], sys.argv[1] == "--media-speech")
elif sys.argv[1:2] in (["--choices"], ["--choices-speech"]):
    import choices
    if sys.argv[1] == "--choices":
        counts = struct.Struct("=7Q")
    choices.verify(sys.modules[__name__], sys.argv[1] == "--choices-speech")
elif sys.argv[1:2] in (["--actions"], ["--actions-speech"]):
    import actions
    if sys.argv[1] == "--actions":
        counts = struct.Struct("=7Q")
    actions.verify(sys.modules[__name__], sys.argv[1] == "--actions-speech")
elif sys.argv[1:2] in (["--toasts"], ["--toasts-speech"]):
    import toasts
    if sys.argv[1] == "--toasts":
        counts = struct.Struct("=7Q")
    toasts.verify(sys.modules[__name__], sys.argv[1] == "--toasts-speech")
elif sys.argv[1:2] in (["--surfaces"], ["--surfaces-speech"]):
    import surfaces
    if sys.argv[1] == "--surfaces":
        counts = struct.Struct("=7Q")
    surfaces.verify(sys.modules[__name__], sys.argv[1] == "--surfaces-speech")
elif sys.argv[1:2] == ["--slider-cost"]:
    import slider
    counts = struct.Struct("=7Q")
    slider.cost(sys.modules[__name__], *sys.argv[2:])
elif sys.argv[1:2] == ["--slider-speech"]:
    import slider
    slider.verify(sys.modules[__name__])
elif sys.argv[1:2] == ["--toggle-speech"]:
    import toggle
    toggle.verify(sys.modules[__name__], *sys.argv[2:])
elif sys.argv[1:2] == ["--contracts"]:
    import contracts
    counts = struct.Struct("=7Q")
    contracts.verify(sys.modules[__name__], int(sys.argv[2]) if len(sys.argv) > 2 else 1)
elif sys.argv[1:] == ["--scheduling"]:
    import scheduling
    scheduling.verify(sys.modules[__name__])
elif sys.argv[1:] == ["--layout"]:
    import layout
    layout.verify(sys.modules[__name__])
elif sys.argv[1:2] == ["--resize-cost"]:
    import layout
    counts = struct.Struct("=7Q")
    layout.measure(sys.modules[__name__],sys.argv[2],int(sys.argv[3]))
elif sys.argv[1:] == ["--layout-scale"]:
    import layout
    layout.scale(sys.modules[__name__])
elif sys.argv[1:2] == ["--adaptive"]:
    import layout
    layout.adaptive(sys.modules[__name__], *sys.argv[2:])
elif sys.argv[1:2] == ["--motion"]:
    import motion
    motion.verify(sys.modules[__name__], *sys.argv[2:])
elif sys.argv[1:2] == ["--motion-present"]:
    import motion
    counts = struct.Struct("=7Q")
    motion.measure(sys.modules[__name__],sys.argv[2],int(sys.argv[3]),present=True)
elif sys.argv[1:2] == ["--motion-cost"]:
    import motion
    motion.measure(sys.modules[__name__],sys.argv[2],int(sys.argv[3]))
elif sys.argv[1:2] == ["--text-fixture"]:
    import metrics
    metrics.fixture(sys.modules[__name__])
elif sys.argv[1:2] == ["--popover-startup"]:
    import metrics
    metrics.startup(sys.modules[__name__], sys.argv[2], accessible=True, process_cpu=True)
elif sys.argv[1:2] in (["--text-startup"],["--motion-startup"],["--layer-startup"]):
    import metrics
    metrics.startup(sys.modules[__name__], sys.argv[2], accessible=sys.argv[1] == "--layer-startup")
elif sys.argv[1:2] == ["--text-cost"]:
    import metrics
    base = Path(sys.argv[2]).resolve(strict=True)
    for i in range(1,4):
        for exe,name in [(base,"before"),(plain,"after")]:
            measure(exe,name,i,metrics.field_probe)
    for i in range(1,4):
        measure(plain,"limit",i,metrics.limit_probe)
elif sys.argv[1:2] == ["--text"]:
    import metrics
    metrics.verify(sys.modules[__name__], *sys.argv[2:])
elif sys.argv[1:2] == ["--localization"]:
    import localization
    localization.verify(sys.modules[__name__], *sys.argv[2:])
elif sys.argv[1:2] == ["--localization-cost"]:
    import localization
    base = Path(sys.argv[2]).resolve(strict=True)
    for i in range(1,4):
        for exe,name in [(base,"before"),(plain,"after")]:
            measure(exe,name,i,localization.device_probe)
elif sys.argv[1:2] == ["--direction-cost"]:
    import direction
    direction.measure(sys.modules[__name__], *sys.argv[2:])
elif sys.argv[1:2] == ["--direction"]:
    import direction
    direction.verify(sys.modules[__name__], *sys.argv[2:])
elif sys.argv[1:2] == ["--density"]:
    import density
    density.verify(sys.modules[__name__], *sys.argv[2:])
elif sys.argv[1:] == ["--tokens"]:
    verify_tokens()
elif len(sys.argv) == 2:
    base = Path(sys.argv[1]).resolve(strict=True)
    desktop = Desktop()
    for i in range(1,4):
        for exe, name in [(base,"before"), (plain,"after")]:
            measure(exe,name,i)
    for i in range(1,4):
        measure(plain,"system",i)
else:
    verify()
