"""Read the gallery's actual slider values over AT-SPI and check focus with Orca."""
from pathlib import Path
import time
from gi.repository import Atspi
from contracts import node, observe, target
from toggle import Speech


def verify(h):
    Atspi.init()
    try:
        with h.launch(h.reader):
            root = h.until(h.app, 'registration')
            h.control(*target(h, root, 'Slider & Toggle', Atspi.Role.PUSH_BUTTON))
            h.drain(.6)
            sliders = [n for n in h.tree(root) if n.get_role() == Atspi.Role.SLIDER]
            assert [n.get_name() for n in sliders] == ['Voice', 'Music', 'Game', 'Monitor', 'Balance']
            voice, _, _, monitor, balance = sliders

            def check(item, current, text, low=-60, high=0, enabled=True):
                assert item == node(h, root, item.get_name(), Atspi.Role.SLIDER)
                flags = item.get_state_set()
                for flag in (Atspi.StateType.ENABLED, Atspi.StateType.SENSITIVE, Atspi.StateType.FOCUSABLE):
                    assert flags.contains(flag) == enabled, (flag, item.get_name())
                actual = (Atspi.Value.get_minimum_value(item), Atspi.Value.get_current_value(item),
                          Atspi.Value.get_maximum_value(item), Atspi.Value.get_text(item))
                print(item.get_name(), actual, flush=True)
                assert actual == (low, current, high, text), actual

            check(voice, -12, '-12 dB')
            check(monitor, -36, '-36 dB', enabled=False)
            assert not Atspi.Component.grab_focus(monitor)
            check(balance, 0, 'Center', -50, 50)
            speech = Speech()
            try:
                assert Atspi.Component.grab_focus(voice)
                for key, value, text in [(None, -12, '-12 dB'), ('Up', -11, '-11 dB'),
                                         ('Home', -60, 'Silent'), ('End', 0, '0 dB')]:
                    if key:
                        h.control(key)
                    h.drain(.75)
                    spoken = speech.read()
                    print(key, spoken, flush=True)
                    assert spoken.count(text) == 1, (key, spoken)
                    if key is None:
                        assert 'Voice' in spoken and 'slider' in spoken, spoken
                    check(voice, value, text)
                    assert voice.get_state_set().contains(Atspi.StateType.FOCUSED)
                # Exercise Orca's two-second description cache. Read the
                # refocus utterance separately from the Home announcement.
                start = time.monotonic()
                h.control('Home')
                check(voice, -60, 'Silent')
                h.control('Tab')
                mute = node(h, root, 'Mute voice', Atspi.Role.TOGGLE_BUTTON)
                assert mute.get_state_set().contains(Atspi.StateType.FOCUSED)
                speech.read()
                h.control('Shift+Tab')
                assert voice.get_state_set().contains(Atspi.StateType.FOCUSED)
                elapsed = time.monotonic() - start
                h.drain(.7)
                spoken = speech.read()
                print('refocus', elapsed, spoken, flush=True)
                assert elapsed < 2 and 'Voice' in spoken and 'slider' in spoken, spoken
                assert 'Silent' in spoken[spoken.index('Voice'):] and '0 dB' not in spoken, spoken
            finally:
                speech.log.close()
    finally:
        Atspi.exit()


def cost(h, baseline=None):
    """Compare real arrow input on the same control before and after promotion."""
    binary = Path(baseline).resolve(strict=True) if baseline else h.reader
    role = Atspi.Role.PUSH_BUTTON if baseline else Atspi.Role.SLIDER
    Atspi.init()
    try:
        with h.launch(binary) as (proc, stats, _):
            root = h.until(h.app, 'registration')
            h.control(*target(h, root, 'Slider & Toggle', Atspi.Role.PUSH_BUTTON))
            voice = node(h, root, 'Voice', role)
            assert Atspi.Component.grab_focus(voice)
            h.drain(.6)
            assert voice.get_state_set().contains(Atspi.StateType.FOCUSED)
            idle = observe(h, proc, stats, lambda: time.sleep(3))
            active = observe(h, proc, stats, lambda: [h.control(k) for k in ('Up', 'Down') * 5])
            rss = int((Path('/proc') / str(proc.pid) / 'status').read_text().split('VmRSS:')[1].split()[0])
            print('baseline' if baseline else 'candidate', idle, active, 'RSS KiB', rss, flush=True)
            assert not (idle.presents or idle.failures or active.failures)
            assert 10 <= active.presents <= 20
            assert voice.get_state_set().contains(Atspi.StateType.FOCUSED)
            if not baseline:
                assert Atspi.Value.get_current_value(voice) == -12
    finally:
        Atspi.exit()
