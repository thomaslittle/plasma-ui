"""Check real Orca utterances sent through Speech Dispatcher to eSpeak NG."""
from pathlib import Path
from xml.etree import ElementTree
import os


class Speech:
    def __init__(self):
        assert os.environ['PLASMA_PRIVATE_XVFB'] == '1'
        self.audio = Path.home() / 'voice.raw'
        self.start = self.audio.stat().st_size
        self.log = (Path.home() / 'log/speech-dispatcher.log').open(errors='replace')
        self.log.seek(0, 2)
        self.utterances = []
        self.pending = ""

    def read(self):
        # Read only new records. Speech Dispatcher's full trace also contains
        # queue, index and cancellation copies, which are not utterances.
        sent = []
        # Alert titles and bodies can span lines. Keep an incomplete
        # command until the output module receives the closing marker.
        data = self.pending + self.log.read()
        self.pending = ""
        prefix = "Command sent to output module: |<speak>"
        for command in data.split(prefix)[1:]:
            xml, end, _ = command.partition("</speak>|")
            if not end:
                self.pending = prefix + command
                continue
            root = ElementTree.fromstring("<speak>" + xml + "</speak>")
            sent.append("".join(root.itertext()).strip())
        self.utterances.extend(sent)
        return sent

    def check(self, step):
        sent = self.read()
        expected = {
            'focused': 'Session active',
            'locked': 'checked',
            'filtered': 'Filter devices',
            'mixed': 'check box partially checked.',
            'all': 'checked',
            'hint': 'Use the same name in OBS.',
            'error': 'Enter a source name.',
            'status': 'Connected',
            'changed': 'Connecting',
        }
        end = self.audio.stat().st_size
        if step in expected:
            assert sent.count(expected[step]) == 1, (step, sent)
            with self.audio.open('rb') as audio:
                audio.seek(self.start)
                assert any(audio.read(end - self.start)), (step, 'No nonzero PCM')
            print('Orca', step, repr(expected[step]), 'interval PCM bytes', end-self.start)
        self.start = end

    def finish(self):
        self.check('exit')
        self.log.close()
        text = self.utterances
        # Include composites, e.g. a second copy inside a changed entry name.
        for message in ('Enter a source name.', 'Filter devices', 'Select all',
                        'Session active', 'Connected', 'Connecting'):
            assert sum(value.count(message) for value in text) == 1, (message, text)
        assert text.count('checked') == 2 and 'mixed.' not in text
        print('Orca focus, state and validation passed without duplicate speech')
