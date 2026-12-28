"""Private gallery, XTest and AT-SPI checks of Studio Mix controls."""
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
    out = h.out.parent/'actions'
    out.mkdir(parents=True, exist_ok=True)
    button = Atspi.Role.PUSH_BUTTON
    toggle = Atspi.Role.TOGGLE_BUTTON

    def click(name, role=button):
        h.control(*target(h, root, name, role))

    def focused(name, role=button):
        item = node(h, root, name, role)
        assert item.get_state_set().contains(Atspi.StateType.FOCUSED), name

    def channels(*active):
        for name in ('Voice', 'Music', 'Game'):
            states = node(h, root, name, toggle).get_state_set()
            assert states.contains(Atspi.StateType.PRESSED) == (name in active), (name, active)

    def result(text):
        assert any(n.get_name() == text for n in h.tree(root)), text

    click('Button')
    for narrow in (False, True):
        if narrow:
            h.control('narrow')
            h.drain(.35)
        tag = theme + ('-narrow' if narrow else '-wide')
        box = (0, 0, 480, 470) if narrow else (0, 0, 820, 486)

        def capture(state):
            h.grab(box).save(out/f'{tag}-{state}.png')

        click('Actions')
        focused('Save mix')
        if speech:
            voice = Speech()
            try:
                for key, name in [('Tab', 'Add channel'), ('Tab', 'Simulate load'), ('Tab', 'Play'),
                                  ('Right', 'Stop'), ('Tab', 'Multiple'), ('Tab', 'Voice'),
                                  ('Right', 'Music'), ('space', 'pressed')]:
                    h.control(key)
                    h.drain(.62)
                    words = voice.read()
                    print(key, words, flush=True)
                    assert words.count(name) == 1, (name, words)
                    if name == 'Voice':
                        assert 'toggle button pressed.' in words, words
                    if name == 'Music':
                        assert 'toggle button not pressed.' in words, words
                channels('Voice', 'Music')
            finally:
                voice.log.close()
            return

        h.control('Return')
        result('Mix saved')
        h.control('Tab')
        focused('Add channel')
        h.control('space')
        result('Channel added')
        h.control('Tab')
        focused('Simulate load')
        h.control('Return')
        save = node(h, root, 'Save mix', button)
        assert not save.get_state_set().contains(Atspi.StateType.ENABLED)
        assert save.get_description() == 'Saving', save.get_description()
        target(h, root, 'Record', button, enabled=False)
        capture('busy')
        h.control('Return')
        h.control('Tab')
        focused('Play')
        h.control('Right')
        focused('Stop')
        result('Channel added')
        h.control('Return')
        result('Stopped')
        h.control('Tab')
        focused('Multiple')
        h.control('Tab')
        focused('Voice', toggle)
        channels('Voice')
        h.control('Right')
        focused('Music', toggle)
        h.control('space')
        channels('Voice', 'Music')
        capture('multiple')
        if not narrow:
            idle = observe(h, proc, stats, lambda: time.sleep(3))
            print(theme, 'idle', idle, flush=True)
            assert not (idle.presents or idle.failures or idle.present_ns), idle
            assert 0 < idle.wakes <= 3 and idle.process_ns * 100 < idle.elapsed_ns, idle
            active = observe(h, proc, stats, lambda: [h.control('space') for _ in range(8)])
            print(theme, '8 toggles', active, flush=True)
            assert 8 <= active.presents <= 16 and not active.failures, active
            channels('Voice', 'Music')
        h.control('Shift+Tab')
        focused('Multiple')
        h.control('Shift+Tab')
        focused('Stop')
        click('Play')
        result('Playing')
        click('Multiple')
        channels('Voice')
        click('Voice', toggle)
        channels()
        click('Optional')
        channels('Voice')
        click('Game', toggle)
        click('Game', toggle)
        channels('Game')
        click('Vertical')
        h.control('Shift+Tab')
        focused('Game', toggle)
        h.control('Up')
        focused('Music', toggle)
        h.control('Return')
        channels('Music')
        h.control('Shift+Tab')
        focused('Required')
        h.control('Shift+Tab')
        focused('Play')
        h.control('Down')
        focused('Stop')
        capture('vertical')
        click('Back to Button')
        focused('Actions')
        print(tag, 'passed', flush=True)
