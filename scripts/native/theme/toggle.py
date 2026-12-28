"""Private Orca speech test for a named, controlled Toggle."""
from pathlib import Path
import sys
import time
import json
from gi.repository import Atspi
from contracts import node, target, observe
from budgets import budget
sys.path.insert(0, str(Path(__file__).resolve().parents[1]/'atspi'))
from speech import Speech


def verify(h, baseline=None, *, theme=None):
    binary = Path(baseline).resolve(strict=True) if baseline else h.reader
    role = Atspi.Role.PUSH_BUTTON if baseline else Atspi.Role.TOGGLE_BUTTON
    Atspi.init()
    try:
        if theme:
            h.path.parent.mkdir(parents=True, exist_ok=True)
            h.path.write_text("1000\n" if theme == 'dark' else "1101\n")
        with h.launch(binary) as (proc, stats, startup):
            root = h.until(h.app, 'registration')
            h.control(*target(h, root, 'Slider & Toggle', Atspi.Role.PUSH_BUTTON))
            h.drain(.6)
            voice = node(h, root, 'Mute voice', role)
            assert not node(h, root, 'Mute monitor', role).get_state_set().contains(Atspi.StateType.ENABLED)
            h.control(*target(h, root, 'Voice', Atspi.Role.PUSH_BUTTON if baseline else Atspi.Role.SLIDER))
            h.drain(.65)
            if theme:
                h.expect(h.dark if theme == 'dark' else h.light)
                h.control('Tab')
                h.control('space')
                flag = Atspi.StateType.CHECKED if baseline else Atspi.StateType.PRESSED
                assert voice.get_state_set().contains(flag)
                assert voice.get_state_set().contains(Atspi.StateType.FOCUSED)
                rev = 'before' if baseline else 'after'
                folder = h.out.parent/'toggle'
                folder.mkdir(exist_ok=True)
                h.grab((0, 0, 820, 486)).save(folder/f'{rev}-{theme}.png')
                h.drain(.45)
                idle = observe(h, proc, stats, lambda: time.sleep(3))
                active = observe(h, proc, stats, lambda: [h.control('space') for _ in range(8)])
                budget(idle, active, 8)
                assert voice.get_state_set().contains(flag)
                rss = int((Path('/proc')/str(proc.pid)/'status').read_text().split('VmRSS:')[1].split()[0])
                print(json.dumps(dict(revision=rev, theme=theme, startup_ms=round(startup, 3),
                      rss_kib=rss, idle_ms=round(idle.elapsed_ns/1e6, 3),
                      idle_cpu_pct=round(100*idle.process_ns/idle.elapsed_ns,5),
                      idle_presents=idle.presents, idle_wakes=idle.wakes, idle_allocs=idle.allocs,
                      keys=8, presents=active.presents, failed=active.failures,
                      cpu_us_per_key=round(active.process_ns/8000,2),
                      present_us_per_key=round(active.present_ns/8000,2),
                      allocs=active.allocs, alloc_bytes=active.alloc_bytes)))
                return
            speech = Speech()
            for key, pressed in [('Tab',False), ('space',True), ('Tab',None), ('Shift+Tab',True),
                                 ('Return',False), ('Tab',None), ('Shift+Tab',False)]:
                h.control(key)
                h.drain(.68)
                spoken = speech.read()
                print(key, pressed, spoken)
                if pressed is None:
                    assert not voice.get_state_set().contains(Atspi.StateType.FOCUSED)
                    continue
                assert voice == node(h, root, 'Mute voice', role)
                assert voice.get_state_set().contains(Atspi.StateType.FOCUSED)
                assert voice.get_state_set().contains(Atspi.StateType.CHECKED if baseline else Atspi.StateType.PRESSED) == pressed
                if not baseline:
                    state = 'pressed' if pressed else 'not pressed'
                    if 'Tab' in key:
                        state = f'toggle button {state}.'
                        assert spoken.count('Mute voice') == 1, spoken
                    reports = [text for text in spoken if 'pressed' in text or 'checked' in text]
                    assert reports == [state], (key, spoken)
                    assert not voice.get_state_set().contains(Atspi.StateType.CHECKED)
                    assert not voice.get_description()
            speech.log.close()
    finally:
        Atspi.exit()
