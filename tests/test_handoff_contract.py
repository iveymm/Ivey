import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1] / 'src'


class HandoffContract(unittest.TestCase):
    def test_handoff_does_not_write_uri_to_disk(self):
        win = (ROOT / 'ui/win.rs').read_text()
        self.assertNotIn('repl(&call_mark(), s.as_bytes()', win)
        self.assertNotIn('let txt = std::fs::read_to_string(call_mark())', win)
        self.assertIn('TcpStream::connect', win)
        self.assertIn('TcpListener::bind', win)

    def test_front_ack_after_dispatch(self):
        types = (ROOT / 'ui/types.rs').read_text()
        recv = (ROOT / 'ui/recv.rs').read_text()
        self.assertIn('Front(String, mpsc::Sender<()>)', types)
        self.assertIn('let _ = ack.send(())', recv)
        self.assertLess(recv.index('self.byurl(&text)'), recv.index('let _ = ack.send(())'))

    def test_pairing_key_tempfile_is_private_at_creation(self):
        save = (ROOT / 'gameinfo/save.rs').read_text()
        self.assertIn('OpenOptionsExt', save)
        self.assertIn('.mode(0o600)', save)
        self.assertNotIn('fs::File::create(&tmp)', save)

    def test_remote_queue_does_not_resurrect_after_unpair(self):
        remote = (ROOT / 'remote.rs').read_text()
        click = (ROOT / 'ui/lists/click.rs').read_text()
        self.assertIn('pub fn keep_for(p: &Pair, left: &Left)', remote)
        self.assertIn('remote::keep_for(&p, &remote::again(pending, &failed))?', click)
        self.assertIn('store::lock("remote.lock")', remote)
