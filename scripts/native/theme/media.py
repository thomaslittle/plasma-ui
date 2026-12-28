"""Private gallery, XTest and AT-SPI checks of media controls."""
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
    out = h.out.parent/'media'
    out.mkdir(parents=True, exist_ok=True)
    button, image = Atspi.Role.PUSH_BUTTON, Atspi.Role.IMAGE
    alt = 'Sunset over Violet Lake'

    def click(name):
        h.control(*target(h, root, name, button))

    def focused(name):
        assert node(h, root, name, button).get_state_set().contains(Atspi.StateType.FOCUSED), name

    def extent(obj):
        r = Atspi.Component.get_extents(obj, Atspi.CoordType.WINDOW)
        return r.x, r.y, r.x + r.width, r.y + r.height

    click('Activity chart')
    for narrow in (False, True):
        if narrow:
            h.control('narrow')
            h.drain(.35)
        tag = theme + ('-narrow' if narrow else '-wide')
        box = (0, 0, 480, 470) if narrow else (0, 0, 820, 486)

        def capture(label):
            h.grab(box).save(out/f'{tag}-{label}.png')

        click('Media')
        focused('Contain')
        if speech:
            h.drain(.65)
            voice = Speech()
            try:
                for key, name in [('Tab', 'Load'), ('Tab', 'Show all'), ('Tab', 'Reverse signal'),
                                  ('Shift+Tab', 'Show all'), ('Shift+Tab', 'Load')]:
                    h.control(key)
                    h.drain(.62)
                    words = voice.read()
                    print(key, words, flush=True)
                    assert words.count(name) == 1, (name, words)
            finally:
                voice.log.close()
            return

        capture('cover')
        frame = extent(node(h, root, alt, image))
        assert frame[2] <= box[2] and frame[3] <= box[3], frame
        cover = h.grab(frame)
        assert len(cover.getcolors(1000000)) > 80, 'Missing landscape'
        source = node(h, root, 'Local artwork. Changes stay in this preview.', Atspi.Role.LABEL)
        x, y, right, bottom = extent(source)
        assert right-x == bottom-y == 1, (x, y, right, bottom)
        for name in ('Nova Studio', 'Eli Park', 'Mira Chen', '2 more people', 'Microphone', 'Headphones'):
            item = node(h, root, name, image)
            assert 'Action' not in item.get_interfaces()
        tile = h.grab(extent(node(h, root, 'Nova Studio', image)))
        assert any(pixel[:3] == (255, 220, 156) for _, pixel in tile.getcolors(10000)), 'Missing texture'
        h.control('space')
        focused('Cover')
        assert extent(node(h, root, alt, image)) == frame
        assert h.grab(frame).tobytes() != cover.tobytes()
        h.control('Tab')
        focused('Load')
        h.control('Return')
        assert node(h, root, alt, image).get_description() == 'Loading'
        capture('loading')
        h.control('space')
        focused('Retry')
        assert node(h, root, alt, image).get_description() == 'Unavailable'
        capture('failed')
        click('Retry')
        assert not node(h, root, alt, image).get_description()
        click('Show all')
        node(h, root, 'Sam Lin', image)
        assert not any(n.get_name() == '2 more people' for n in h.tree(root))
        h.control('Tab')
        focused('Reverse signal')
        arrow = node(h, root, 'Reverse signal', button)
        r = extent(arrow)
        assert r[2] <= box[2] and r[3] <= box[3], r
        forward = h.grab(r)
        h.control('space')
        focused('Reverse signal')
        assert h.grab(r).tobytes() != forward.tobytes()
        capture('contain')
        if not narrow:
            h.drain(.35)
            idle = observe(h, proc, stats, lambda: time.sleep(3))
            active = observe(h, proc, stats, lambda: [h.control('space') for _ in range(8)])
            print(theme, 'idle', idle, '8 flips', active, flush=True)
            assert not (idle.presents or idle.failures or idle.present_ns), idle
            assert 0 < idle.wakes <= 3 and idle.process_ns * 100 < idle.elapsed_ns, idle
            assert 8 <= active.presents <= 16 and not active.failures, active
        assert arrow.do_action(0)
        h.drain(.25)
        assert h.grab(r).tobytes() == forward.tobytes()
        click('Back')
        focused('Media')
        print(tag, 'passed', flush=True)
