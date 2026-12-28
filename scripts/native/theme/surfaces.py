"""Private gallery checks for hover surfaces and edge panels."""
import time
from gi.repository import Atspi
from contracts import node, observe, target
from toggle import Speech


def verify(h, speech):
    Atspi.init()
    try:
        for theme, code in [('dark',1000), ('light',1101), ('contrast',1200)]:
            h.path.parent.mkdir(parents=True, exist_ok=True)
            h.path.write_text(f"{code}\n")
            with h.launch(h.reader) as (proc, stats, startup):
                root = h.until(h.app, 'registration')
                exercise(h, root, theme, speech, proc, stats, startup)
            if speech:
                break
    finally:
        Atspi.exit()


def exercise(h, root, theme, speech, proc, stats, startup):
    out = h.out.parent/'surfaces'
    out.mkdir(parents=True,exist_ok=True)
    button = Atspi.Role.PUSH_BUTTON

    def point(label):
        return target(h, root, label, button)

    def click(label):
        h.control(*point(label))

    def focused(label):
        obj = node(h, root, label, button)
        assert obj.get_state_set().contains(Atspi.StateType.FOCUSED), label

    click("Button")
    click("Surfaces")
    h.drain(.3)
    focused("Back to Button")
    save = node(h, root, 'Save', button)
    hint = "Save a local copy of the mix."
    assert save.get_description() == hint, save.get_description()
    if speech:
        voice = Speech()
        try:
            h.control('Tab')
            h.drain(.8)
            words = voice.read()
            print('Tooltip', words)
            assert 'Save' in words and hint in words, words
        finally:
            voice.log.close()
        return
    for narrow in (False,True):
        if narrow:
            h.control("narrow")
            h.drain(.45)
        box = (0,0,480,470) if narrow else (0,0,820,486)
        tag = theme + ('-narrow' if narrow else '-wide')

        def capture(label):
            h.grab(box).save(out/f'{tag}-{label}.png')
            if not narrow and label != 'drawer':
                idle = observe(h, proc, stats, lambda: time.sleep(3))
                # AT-SPI bus maintenance allocates in longer sessions. Log those
                # process-wide requests separately from scene redraws.
                assert not (idle.presents or idle.failures or idle.present_ns), idle
                assert 0 < idle.wakes <= 3 and idle.process_ns * 100 < idle.elapsed_ns, idle
                print(tag, label, 'startup ms', startup, 'idle', idle, flush=True)

        h.control('motion',10,10)
        h.control('motion',*point("Save"))
        early = h.grab(box)
        h.drain(.55)
        shown = h.grab(box)
        assert shown.tobytes() != early.tobytes(), tag
        capture('tooltip')
        h.control('Escape')
        h.drain(.55)
        assert h.grab(box).tobytes() == early.tobytes(), 'Escape must suppress hover'
        h.control('motion',10,10)
        pin = 'Unpin workspace' if narrow else 'Pin workspace'
        h.control("motion", *point("Studio"))
        h.drain(.5)
        h.control("motion", *point(pin))
        h.drain(.5)
        point(pin)
        h.control("motion", 10, 10)
        h.drain(.4)
        assert not any(n.get_name() == pin for n in h.tree(root))
        assert Atspi.Component.grab_focus(node(h, root, 'Save', button))
        h.drain(.3)
        focused("Save")
        h.control("Tab")
        focused("Studio")
        h.control("Return")
        h.drain(.25)
        capture('card')
        focused(pin)
        click(pin)
        h.control('Escape')
        h.control('motion',10,10)
        click("Details")
        focused('Close')
        h.control('Tab')
        meters = node(h, root, "Show peak levels", Atspi.Role.CHECK_BOX)
        assert meters.get_state_set().contains(Atspi.StateType.FOCUSED)
        h.control('space')
        h.control('Tab')
        focused("Close")
        capture('sheet')
        h.control("Escape")
        focused("Details")
        click("Activity")
        focused("Close")
        capture('drawer')
        initial = point("Resize drawer")[1]
        h.control("Tab")
        focused("Resize drawer")
        h.control("End")
        h.drain(.3)
        capture('expanded')
        x, y = point("Resize drawer")
        assert y < initial - 120
        h.control(x,y,x,y+110)
        assert y + 60 < point("Resize drawer")[1] < initial - 50, (y, point("Resize drawer"),initial)
        h.control("Escape")
        focused("Activity")
        print(tag,'passed',flush=True)
