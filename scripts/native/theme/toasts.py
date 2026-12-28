"""Private Status → Notifications checks with the real gallery and optional Orca."""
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
                root = h.until(h.app, "registration")
                exercise(h, root, theme, speech, proc, stats, startup)
            if speech:
                break
            h.until(lambda: not h.app(), "exit")
    finally:
        Atspi.exit()


def exercise(h, root, theme, speech, proc, stats, startup):
    out = h.out.parent/'toasts'
    out.mkdir(parents=True, exist_ok=True)
    role = Atspi.Role.PUSH_BUTTON

    def point(name):
        return target(h, root, name, role)

    def click(name):
        h.control(*point(name))

    def focused(name):
        button = node(h, root, name, role)
        assert button.get_state_set().contains(Atspi.StateType.FOCUSED), name

    def label(name):
        return any(n.get_name() == name for n in h.tree(root))

    click("Status")
    click("Notifications")
    focused("Save mix")
    if speech:
        voice = Speech()
        announcements = []

        def on_announcement(event, *_):
            announcements.append((event.any_data, event.detail1))

        listener = Atspi.EventListener.new(on_announcement)
        assert listener.register("object:announcement")
        try:
            for name, expected in [("Save mix", "Mix saved"), ("Save mix", ""),
                                   ("Sync", ""), ("Dismiss", "Sync failed"), ("Retry", "Sync complete")]:
                click(name)
                h.drain(.75)
                words = voice.read()
                print(name, words, announcements, flush=True)
                messages = [text for text in words if any(term in text for term in
                            ("Mix saved", "Sync failed", "Sync complete"))]
                if expected:
                    priority = Atspi.Live.ASSERTIVE if expected == "Sync failed" else Atspi.Live.POLITE
                    assert len(announcements) == 1 and announcements[0][1] == priority
                    assert announcements[0][0].startswith(expected)
                    assert len(messages) == 1 and expected in messages[0], messages
                else:
                    assert not messages and not announcements, (messages, announcements)
                announcements.clear()
        finally:
            listener.deregister("object:announcement")
            voice.log.close()
        return

    for narrow in (False, True):
        if narrow:
            h.control("narrow")
            h.drain(.35)
        tag = theme + ('-narrow' if narrow else '-wide')
        box = (0, 0, 480, 470) if narrow else (0, 0, 820, 486)

        def capture(state):
            h.grab(box).save(out/f'{tag}-{state}.png')

        click("Save mix")
        assert label("Mix saved")
        if theme == "dark" and not narrow:
            # Hover, acquire focus and move away. Both pauses together outlast
            # the five-second expiry. Expiry resumes after focus also leaves.
            h.control("motion", *point("Dismiss"))
            h.drain(2.7)
            assert Atspi.Component.grab_focus(node(h, root, "Dismiss", role))
            h.control("motion", 10, 10)
            h.drain(2.7)
            focused("Dismiss")
            h.control("Shift+Tab")
            focused("Sync")
            h.until(lambda: not label("Mix saved"), "timed removal")
            focused("Sync")
            click("Save mix")
        click("Remove")
        click("Sync")
        click("Remove")
        assert label("1 visible  ·  2 waiting")
        capture('queue')
        click("Dismiss")
        focused("Save mix")
        assert label("Track removed") and label("1 visible  ·  1 waiting")
        capture('action')
        click("Undo")
        focused("Remove")
        assert label("Voice restored") and label("Sync failed")
        h.control("Tab")
        focused("Sync")
        h.control("Tab")
        focused("Retry")
        capture('error')
        if not narrow:
            idle = observe(h, proc, stats, lambda: time.sleep(3))
            assert not (idle.presents or idle.failures or idle.present_ns), idle
            assert 0 < idle.wakes <= 3 and idle.process_ns * 100 < idle.elapsed_ns, idle
            print(tag, 'startup ms', startup, 'idle', idle, flush=True)
        h.control("Return")
        focused("Sync")
        assert label("Sync complete") and label("Queue empty")
        click("Sync")
        h.control("Tab")
        focused("Retry")
        h.control("Escape")
        focused("Sync")
        assert label("Queue empty")
        print(tag, "passed", flush=True)
