"""Private gallery, XTest and AT-SPI checks of the simulated sample import."""
import time
from gi.repository import Atspi
from contracts import node, observe, target
from toggle import Speech


def verify(h, mode):
    Atspi.init()
    try:
        theme = 'dark' if mode == 'speech' else mode
        code = {'dark': 1000, 'light': 1101, 'contrast': 1200}[theme]
        h.path.parent.mkdir(parents=True, exist_ok=True)
        h.path.write_text(f"{code}\n")
        with h.launch(h.reader) as (proc, stats, startup):
            root = h.until(h.app, 'registration')
            exercise(h, root, theme, mode == 'speech', proc, stats)
    finally:
        Atspi.exit()


def exercise(h, root, theme, speech, proc, stats):
    out = h.out.parent/'loading'
    out.mkdir(parents=True, exist_ok=True)
    role, state = Atspi.Role, Atspi.StateType
    button, toggle = role.PUSH_BUTTON, role.TOGGLE_BUTTON

    def click(name, kind=button):
        h.control(*target(h, root, name, kind))

    def has(name, flag, kind=button):
        return node(h, root, name, kind).get_state_set().contains(flag)

    def focus(name, kind=button):
        assert has(name, state.FOCUSED, kind), name

    def bar(current=None):
        item = node(h, root, 'Sample import', role.PROGRESS_BAR)
        flags = item.get_state_set()
        assert not flags.contains(state.FOCUSABLE) and not Atspi.Component.grab_focus(item)
        assert flags.contains(state.INDETERMINATE) == (current is None)
        assert flags.contains(state.READ_ONLY)
        if current is None:
            assert 'Value' not in item.get_interfaces() and flags.contains(state.BUSY)
            assert item.get_description() == 'Scanning'
        else:
            actual = (Atspi.Value.get_minimum_value(item), Atspi.Value.get_current_value(item),
                      Atspi.Value.get_maximum_value(item), Atspi.Value.get_text(item))
            assert actual == (0, current, 8, f'{current} of 8'), actual

    click('Activity chart')
    for narrow in (False, True):
        if narrow:
            h.control('narrow')
            h.drain(.35)
        box = (0, 0, 480, 470) if narrow else (0, 0, 820, 486)
        for compact in (False, True):
            if has('Compact density', state.PRESSED, toggle) != compact:
                click('Compact density', toggle)
            assert has('Compact density', state.PRESSED, toggle) == compact
            tag = '-'.join((theme, 'narrow' if narrow else 'wide', 'compact' if compact else 'regular'))

            def capture(stage):
                h.grab(box).save(out/f'{tag}-{stage}.png')

            click('Loading')
            focus('Start import')
            if speech:
                h.drain(.6)
                voice = Speech()
                try:
                    for key in ['Return', 'Tab', 'Return', 'Return', 'Return', 'Return', 'Return']:
                        h.control(key)
                        h.drain(.9)
                        print(key, voice.read(), flush=True)
                    transcript = ' '.join(voice.utterances)
                    for text, count in [('Scanning sample folder', 2), ('Import interrupted', 1),
                                        ('Importing 3 of 8 samples', 1), ('Import complete', 1)]:
                        assert transcript.count(text) == count, (text, transcript)
                finally:
                    voice.log.close()
                return
            h.control('Return')
            focus('Import files')
            bar()
            assert has('Library busy', state.BUSY, role.ANIMATION)
            assert not has('Library busy', state.FOCUSABLE, role.ANIMATION)
            capture('scan')
            measure = not narrow and not compact
            if measure:
                moving = observe(h, proc, stats, lambda: time.sleep(1.2))
                assert 8 <= moving.presents <= 34 and not moving.failures, moving
            click('Reduce motion', toggle)
            assert has('Reduce motion', state.PRESSED, toggle)
            if measure:
                h.drain(.35)
                still = observe(h, proc, stats, lambda: time.sleep(3))
                print(theme, 'animated', moving, 'reduced', still, flush=True)
                assert not (still.presents or still.failures or still.present_ns), still
                assert 0 < still.wakes <= 3 and still.process_ns * 100 < still.elapsed_ns, still
            click('Import files')
            bar(3)
            capture('files')
            h.control('Tab')
            focus('Simulate error')
            h.control('space')
            focus('Retry')
            node(h, root, 'Import interrupted', role.HEADING)
            capture('error')
            h.control('Tab')
            focus('Dismiss')
            h.control('Return')
            focus('Start import')
            click('Start import')
            click('Simulate error')
            assert node(h, root, 'Retry', button).do_action(0)
            h.drain(.25)
            focus('Import files')
            bar()
            h.control('Return')
            focus('Finish')
            bar(3)
            h.control('Return')
            focus('Done')
            bar(8)
            node(h, root, 'Import complete', role.HEADING)
            capture('complete')
            click('Done')
            focus('Start import')
            click('Back')
            focus('Loading')
            print(tag, 'passed', flush=True)
