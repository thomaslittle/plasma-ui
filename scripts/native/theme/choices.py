"""Private gallery, XTest and AT-SPI checks of routing controls."""
import time
from gi.repository import Atspi
from contracts import node, observe, target
from toggle import Speech


def verify(h, speech):
    Atspi.init()
    try:
        for theme, code in [('dark', 1000), ('light', 1101), ('contrast', 1200)]:
            h.path.parent.mkdir(parents=True, exist_ok=True)
            h.path.write_text(f"{code}\n")
            with h.launch(h.reader) as (proc, stats, startup):
                root = h.until(h.app, 'registration')
                exercise(h, root, theme, speech, proc, stats)
            if speech:
                break
            h.until(lambda: not h.app(), 'exit')
    finally:
        Atspi.exit()


def exercise(h, root, theme, speech, proc, stats):
    out = h.out.parent/'choices'
    out.mkdir(parents=True, exist_ok=True)
    button, check, radio = Atspi.Role.PUSH_BUTTON, Atspi.Role.CHECK_BOX, Atspi.Role.RADIO_BUTTON
    State = Atspi.StateType

    def click(name, role=button):
        h.control(*target(h, root, name, role))

    def state(name, role, flag):
        return node(h, root, name, role).get_state_set().contains(flag)

    def focused(name, role=button):
        assert state(name, role, State.FOCUSED), name

    def checked(name, value, role=check):
        assert state(name, role, State.CHECKED) == value, (name, value)

    def activate(name, role):
        item = node(h, root, name, role)
        assert item.get_n_actions() == 1 and item.do_action(0), name
        h.drain(.28)

    click('Checkbox')
    for narrow in (False, True):
        if narrow:
            h.control('narrow')
            h.drain(.35)
        tag = theme + ('-narrow' if narrow else '-wide')
        box = (0, 0, 480, 470) if narrow else (0, 0, 820, 486)

        def capture(label):
            h.grab(box).save(out/f'{tag}-{label}.png')

        click('Choices')
        focused('Monitor', check)
        if speech:
            h.drain(.65)
            voice = Speech()
            try:
                for key, name in [('Tab', 'Record'), ('Tab', 'All inputs'), ('space', 'checked'),
                                  ('Tab', 'Voice'), ('Tab', 'Music'), ('Tab', 'Use RTL'),
                                  ('Tab', 'Stereo'), ('Right', 'Mono'), ('Tab', 'Done'),
                                  ('Shift+Tab', 'Mono')]:
                    h.control(key)
                    h.drain(.62)
                    words = voice.read()
                    print(key, words, flush=True)
                    assert name in words, (name, words)
                    if name == 'All inputs':
                        assert 'check box partially checked.' in words
                    if name in ('Stereo', 'Mono'):
                        assert 'selected radio button.' in words and 'Channel layout.' in words
            finally:
                voice.log.close()
            return

        capture('mixed')
        target(h, root, 'Sync', check, enabled=False)
        target(h, root, 'Local', radio, enabled=False)
        checked('Local', True, radio)
        target(h, root, '5.1', radio, enabled=False)
        node(h, root, 'Channel layout', Atspi.Role.HEADING)
        for name in ('Stereo', '5.1', 'Mono', 'Local'):
            related = [r.get_target(i).get_name() for r in node(h, root, name, radio).get_relation_set()
                       if r.get_relation_type() == Atspi.RelationType.DESCRIBED_BY
                       for i in range(r.get_n_targets())]
            assert related == ([] if name == 'Local' else ['Channel layout']), (name, related)
        assert state('All inputs', check, State.INDETERMINATE)
        h.control('space')
        checked('Monitor', False)
        activate('Monitor', check)
        checked('Monitor', True)
        click('Record', check)
        checked('Record', True)
        h.control('Tab')
        focused('All inputs', check)
        activate('All inputs', check)
        for name in ('All inputs', 'Voice', 'Music'):
            checked(name, True)
        assert not state('All inputs', check, State.INDETERMINATE)
        h.control('space')
        checked('All inputs', False)
        click('Music', check)
        assert state('All inputs', check, State.INDETERMINATE)
        h.control('Tab')
        focused('Use RTL')
        h.control('Tab')
        focused('Stereo', radio)
        h.control('Right')
        focused('Mono', radio)
        checked('Stereo', False, radio)
        checked('Mono', True, radio)
        capture('mono')
        if not narrow:
            h.drain(.35)
            idle = observe(h, proc, stats, lambda: time.sleep(3))
            active = observe(h, proc, stats, lambda: [h.control('Right') for _ in range(8)])
            print(theme, 'idle', idle, '8 moves', active, flush=True)
            assert not (idle.presents or idle.failures or idle.present_ns), idle
            assert 0 < idle.wakes <= 3 and idle.process_ns * 100 < idle.elapsed_ns, idle
            assert 8 <= active.presents <= 16 and not active.failures, active
        h.control('Tab')
        focused('Done')
        h.control('Shift+Tab')
        focused('Mono', radio)
        h.control('Shift+Tab')
        focused('Use RTL')
        click('Use RTL')
        click('Stereo', radio)
        checked('Stereo', True, radio)
        activate('Mono', radio)
        checked('Mono', True, radio)
        h.control('Right')
        focused('Stereo', radio)
        checked('Stereo', True, radio)
        capture('rtl')
        click('Done')
        focused('Choices')
        print(tag, 'passed', flush=True)
