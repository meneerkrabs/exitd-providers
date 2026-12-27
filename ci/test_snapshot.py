import unittest
from contract import snapshot
import json
class Snapshot(unittest.TestCase):
    def test_fresh(self):
        for i in range(1,29):
            slot='provider-%02d'%i
            data=dict(slot=slot,checked=10000,probe=9900,state='ready',ok=True)
            def read(**kw):return snapshot(json.dumps(dict(data,**kw)),slot,10100)
            self.assertEqual(read(),'passed')
            for change in [dict(slot='other'),dict(checked=0),dict(probe=10001),dict(probe=9000),dict(ok=1),dict(state='failed'),dict(state='absent'),dict(checked=99999)]:
                self.assertNotEqual(read(**change),'passed')
            self.assertEqual(read(state='absent',ok=False,probe=0),'no measurement')
            self.assertEqual(read(state='failed',ok=False),'probe failed')
            self.assertEqual(read(state='stale',ok=False,probe=0),'stale probe')
