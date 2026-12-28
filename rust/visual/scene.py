"""Isolated Linux accessibility session, entered under blood-heavy.lock."""
from contextlib import contextmanager, chdir
from pathlib import Path
import tempfile, os
from capture import capture

@contextmanager
def scene(binary,folder,exercise,args=(),size=(472,334)):
    root=Path(__file__).resolve().parents[1]
    with tempfile.TemporaryDirectory() as tmp, chdir(tmp):
        Path("bus.conf").write_text(f"""<busconfig>
        <type>session</type><listen>unix:tmpdir={tmp}</listen><auth>EXTERNAL</auth>
        <policy context="default">
          <allow send_destination="*"/><allow receive_sender="*"/><allow own="*"/>
        </policy></busconfig>""")
        wrapper=Path(tmp)/'launch' 
        wrapper.write_text("""#!/bin/sh
    export GIO_USE_VFS=local GSETTINGS_BACKEND=memory PLASMA_TREE=tree.json
    exec dbus-run-session --config-file=bus.conf -- "$@"
    """)
        wrapper.chmod(0o700)
        def shutdown():
            # Stop the private client first. Let the session script reap the two
            # accessibility services before removing their isolated home.
            if Path("pid").exists():
                pid=int(Path("pid").read_text())
                if Path(f"/proc/{pid}/exe").resolve()==(binary).resolve():
                    os.kill(pid,15)
        capture(wrapper,folder,exercise,size=size,args=[root/'visual/audit-session',binary,*args],shutdown=shutdown)
        yield
