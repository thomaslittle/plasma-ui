"""Private gallery, XTest and AT-SPI checks of the channel form."""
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
    out = h.out.parent/'number'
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

    spin = role.SPIN_BUTTON
    gain = 'Gain (dB)'
    name = 'Channel name'

    def value(label, kind):
        return Atspi.Text.get_text(node(h, root, label, kind), 0, -1)

    def number(text, amount, formatted=None):
        item = node(h, root, gain, spin)
        actual = (Atspi.Value.get_minimum_value(item), Atspi.Value.get_current_value(item),
                  Atspi.Value.get_maximum_value(item), Atspi.Value.get_text(item))
        assert actual == (-6.0, amount, 0.0, formatted or text), actual
        assert value(gain, spin) == text, (value(gain, spin), text)

    def keys(*names):
        for key in names:
            h.control(key)

    click('Text field')
    click('Inputs')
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

            click('Channel form')
            focus(name, entry)
            if speech:
                h.drain(.8)
                voice = Speech()
                try:
                    for key in ['Tab', 'Tab', 'Up', 'Down', 'Ctrl+a', '9', 'Escape']:
                        h.control(key)
                        h.drain(.75)
                        sent = voice.read()
                        print(key, sent, flush=True)
                        if key in ('Up', 'Down'):
                            expected = '-1.0' if key == 'Up' else '-1.5'
                            number(expected, float(expected))
                            assert expected in sent, (key, sent)
                    transcript = ' '.join(voice.utterances)
                    for phrase in ('Gain', 'spin button', 'Enter a gain', 'invalid entry', 'Entry valid'):
                        assert phrase in transcript, transcript
                finally:
                    voice.log.close()
                return

            keys('Tab', 'Tab')
            focus(gain, spin)
            assert has(gain, state.EDITABLE, spin)
            number('-1.5', -1.5)
            capture('ready')
            keys('Up')
            number('-1.0', -1)
            click('Increase gain')
            focus(gain, spin)
            number('-0.5', -.5)
            keys('Up', 'Up')
            number('0.0', 0)
            assert not has('Increase gain', state.ENABLED)
            keys('Ctrl+a', 'minus', '5', 'period', '9', 'Down')
            number('-6.0', -6)
            assert not has('Decrease gain', state.ENABLED)
            capture('limit')
            keys('Ctrl+a', '9')
            assert has(gain, state.INVALID_ENTRY, spin)
            number('9', -6, '-6.0')
            click('Save channel')
            focus(gain, spin)
            number('9', -6, '-6.0')
            capture('invalid')
            click(name, role.LABEL)
            keys('Ctrl+a', 'BackSpace')
            click('Save channel')
            focus(name, entry)
            keys('x')
            click(gain, role.LABEL)
            focus(gain, spin)
            keys('Escape')
            number('-6.0', -6)
            click('Decimal comma', toggle)
            focus(gain, spin)
            number('-6,0', -6)
            keys('Ctrl+a', 'minus', '2', 'comma', '5', 'Return')
            number('-2,5', -2.5)
            assert not has(gain, state.INVALID_ENTRY, spin)
            click('Save channel')
            node(h, root, 'Channel saved locally.', role.LABEL)
            capture('saved')
            click('Decrease gain')
            number('-3,0', -3)
            click('Restore')
            focus(name, entry)
            number('-2,5', -2.5)
            assert value(name, entry) == 'x'
            if not narrow and not compact:
                click(gain, role.LABEL)
                h.drain(.4)
                idle = observe(h, proc, stats, lambda: time.sleep(3))
                active = observe(h, proc, stats, lambda: keys(*(['Up', 'Down']*4)))
                print(theme, 'idle', idle, '8 steps', active, flush=True)
                assert not (idle.presents or idle.failures or idle.present_ns), idle
                assert idle.process_ns * 100 < idle.elapsed_ns, idle
                assert 8 <= active.presents <= 16 and not active.failures, active
            click('Done')
            focus('Channel form')
            print(tag, 'passed', flush=True)
