"""Private gallery, XTest and AT-SPI checks of the mix queue."""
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
    out = h.out.parent/'content'
    out.mkdir(parents=True, exist_ok=True)
    role, state = Atspi.Role, Atspi.StateType
    button, toggle = role.PUSH_BUTTON, role.TOGGLE_BUTTON

    def click(name, kind=button):
        h.control(*target(h, root, name, kind))

    def has(name, flag, kind=button):
        return node(h, root, name, kind).get_state_set().contains(flag)

    def focus(name, kind=button):
        assert has(name, state.FOCUSED, kind), name

    def rect(name):
        return Atspi.Component.get_extents(node(h, root, name, role.LABEL), Atspi.CoordType.WINDOW)

    click('Segmented control')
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

            click('Content layout')
            focus('Studio mix')
            if speech:
                h.drain(.7)
                voice = Speech()
                try:
                    for key, expected in [('Tab', 'Remove mix'), ('Tab', 'Repeat'),
                                          ('Shift+Tab', 'Remove mix'), ('Return', 'Restore mix'),
                                          ('Return', 'Studio mix')]:
                        h.control(key)
                        h.drain(.7)
                        words = voice.read()
                        print(key, words, flush=True)
                        assert words.count(expected) == 1, (expected, words)
                finally:
                    voice.log.close()
                return

            capture('queue')
            assert has('Studio mix', state.SELECTED)
            for name, kind in [('Play queue', role.GROUPING), ('Mix details', role.GROUPING),
                               ('Mix settings', role.SEPARATOR)]:
                assert not has(name, state.FOCUSABLE, kind)
            assert has('Mix settings', state.HORIZONTAL, role.SEPARATOR)
            for name, value in [('Format', 'Stereo'), ('Sample rate', '48 kHz')]:
                related = [r.get_target(i).get_name() for r in node(h, root, name, role.LABEL).get_relation_set()
                           if r.get_relation_type() == Atspi.RelationType.DESCRIBED_BY
                           for i in range(r.get_n_targets())]
                assert related == [value], (name, related)
                a, b = rect(name), rect(value)
                assert a.width and b.width and b.x+b.width <= box[2], (a, b)
                assert (a.y+a.height <= b.y if narrow else a.x+a.width <= b.x), tag
            h.control('space')
            focus('Studio mix')
            assert not has('Studio mix', state.SELECTED)
            node(h, root, 'No mix selected', role.HEADING)
            click('Studio mix')
            h.control('Tab')
            focus('Remove mix')
            h.control('Tab')
            focus('Repeat', toggle)
            h.control('Return')
            assert has('Repeat', state.PRESSED, toggle)
            node(h, root, 'Loop mix', role.LABEL)
            if not narrow and not compact:
                h.drain(.35)
                idle = observe(h, proc, stats, lambda: time.sleep(3))
                active = observe(h, proc, stats, lambda: [h.control('space') for _ in range(8)])
                print(theme, 'idle', idle, '8 toggles', active, flush=True)
                assert not (idle.presents or idle.failures or idle.present_ns), idle
                assert 0 < idle.wakes <= 3 and idle.process_ns * 100 < idle.elapsed_ns, idle
                assert 8 <= active.presents <= 16 and not active.failures, active
            h.control('Shift+Tab')
            focus('Remove mix')
            if narrow:
                click('Remove mix')
            else:
                h.control('Return')
            focus('Restore mix')
            node(h, root, 'Queue is empty', role.HEADING)
            capture('empty')
            assert node(h, root, 'Restore mix', button).do_action(0)
            h.drain(.3)
            focus('Studio mix')
            assert not has('Repeat', state.PRESSED, toggle)
            click('Back')
            focus('Content layout')
            print(tag, 'passed', flush=True)
