"""Private gallery, XTest and AT-SPI checks of labeled editors."""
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
    out = h.out.parent/'inputs'
    out.mkdir(parents=True, exist_ok=True)
    role, state = Atspi.Role, Atspi.StateType
    button, toggle = role.PUSH_BUTTON, role.TOGGLE_BUTTON

    def click(name, kind=button):
        h.control(*target(h, root, name, kind))

    def has(name, flag, kind=button):
        return node(h, root, name, kind).get_state_set().contains(flag)

    def focus(name, kind=button):
        assert has(name, state.FOCUSED, kind), name

    entry = role.ENTRY

    def value(name):
        return Atspi.Text.get_text(node(h, root, name, entry), 0, -1)

    def related(name, kind, rel):
        return [r.get_target(i).get_name() for r in node(h, root, name, kind).get_relation_set()
                if r.get_relation_type() == rel for i in range(r.get_n_targets())]

    def height():
        return Atspi.Component.get_extents(node(h, root, 'Session notes', entry),
                                           Atspi.CoordType.WINDOW).height

    click('Text field')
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

            click('Inputs')
            focus('Track name', entry)
            capture('ready')
            if speech:
                h.drain(.8)
                voice = Speech()
                try:
                    for key in ['Tab', 'Shift+Tab', 'Ctrl+a', 'BackSpace', 'x', 'Tab']:
                        h.control(key)
                        h.drain(.7)
                        print(key, voice.read(), flush=True)
                    transcript = ' '.join(voice.utterances)
                    for text in ['File name', 'Track name', 'required', 'Shown in the mixer',
                                 'Enter a track name', 'invalid entry', 'Entry valid']:
                        assert text in transcript, (text, transcript)
                    assert transcript.index('invalid entry') < transcript.index('Entry valid'), transcript
                finally:
                    voice.log.close()
                return

            for name in ['Track name', 'File name', 'Session notes']:
                assert not has(name, state.FOCUSABLE, role.LABEL)
                assert related(name, entry, Atspi.RelationType.LABELLED_BY) == [name], name
                assert related(name, role.LABEL, Atspi.RelationType.LABEL_FOR) == [name], name
            assert has('Track name', state.REQUIRED, entry)
            assert related('Track name', entry, Atspi.RelationType.DESCRIBED_BY) == ['Shown in the mixer.']
            assert value('Track name') == 'Studio'
            h.control('Tab')
            focus('File name', entry)
            click('Track name', role.LABEL)
            focus('Track name', entry)
            h.control('Ctrl+a')
            h.control('BackSpace')
            assert value('Track name') == ''
            assert has('Track name', state.INVALID_ENTRY, entry)
            assert related('Track name', entry, Atspi.RelationType.DESCRIBED_BY) == ['Error: Enter a track name.']
            capture('invalid')
            h.control('x')
            assert value('Track name') == 'x'
            assert not has('Track name', state.INVALID_ENTRY, entry)
            click('File name', role.LABEL)
            focus('File name', entry)
            h.control('Tab')
            focus('Clear file name')
            h.control('Return')
            focus('File name', entry)
            assert value('File name') == ''
            h.control('f')
            assert value('File name') == 'f'
            click('Read only', toggle)
            assert has('File name', state.READ_ONLY, entry)
            click('File name', role.LABEL)
            h.control('y')
            assert value('File name') == 'f'
            click('Read only', toggle)
            click('Disable', toggle)
            assert not has('Track name', state.ENABLED, entry)
            assert not has('File name', state.FOCUSABLE, entry)
            capture('disabled')
            click('Disable', toggle)
            click('Session notes', role.LABEL)
            focus('Session notes', entry)
            assert has('Session notes', state.MULTI_LINE, entry)
            before = height()
            for key in ['a', 'Return', 'b', 'Return', 'c']:
                h.control(key)
            print(tag, 'notes', repr(value('Session notes')), before, height(), flush=True)
            assert value('Session notes') == 'a\nb\nc'
            assert height() > before
            h.control('Left')
            h.control('z')
            assert value('Session notes') == 'a\nb\nzc', value('Session notes')
            h.control('Delete')
            assert value('Session notes') == 'a\nb\nz'
            capture('notes')
            h.control('BackSpace')
            assert value('Session notes') == 'a\nb\n'
            click('Larger')
            click('Larger')
            focus('Session notes', entry)
            assert height() > before
            click('Smaller')
            h.control('Ctrl+a')
            h.control('n')
            assert value('Session notes') == 'n'
            if not narrow and not compact:
                click('Read only', toggle)
                h.drain(.4)
                idle = observe(h, proc, stats, lambda: time.sleep(3))
                active = observe(h, proc, stats, lambda: [h.control('space') for _ in range(8)])
                print(theme, 'idle', idle, '8 toggles', active, flush=True)
                assert not (idle.presents or idle.failures or idle.present_ns), idle
                assert 0 < idle.wakes <= 3 and idle.process_ns * 100 < idle.elapsed_ns, idle
                assert 8 <= active.presents <= 16 and not active.failures, active
            click('Back')
            focus('Inputs')
            print(tag, 'passed', flush=True)
