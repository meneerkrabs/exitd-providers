import unittest
from unittest.mock import patch
import contract as c

class Contract(unittest.TestCase):
    def test_absent(self):
        self.assertEqual(c.check(''), 'not configured')
    def test_fail_closed(self):
        for value in ['http://example.org', 'https://user@example.org', 'https://localhost', 'https://example.org:443', 'https://example.org?token=x', 'https://127.0.0.1']:
            with self.assertRaises(ValueError): c.endpoint(value)
    def test_private(self):
        with patch('socket.getaddrinfo', return_value=[(2,1,6,'',('10.0.0.1',443))]):
            with self.assertRaises(ValueError): c.endpoint('https://api.example.org/test')
    def test_contract(self):
        for status, content in [(302,b'{}'),(200,b'{}'),(200,b'{"ok":1}'),(200,b'bad'),(500,b'{"ok":true}')]:
            self.assertFalse(c.accept(status,content))
        self.assertTrue(c.accept(200,b'{"ok":true}'))
    def test_offline(self):
        with patch('contract.endpoint',return_value=('example.org','/check','192.0.2.1')), patch('contract.fetch',return_value=(200,b'{"ok":true}')):
            self.assertEqual(c.check('https://example.org/check'),'passed')
