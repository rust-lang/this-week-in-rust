import unittest

import markdown

from inspect_links import diagnostics, extract_links


class LinkFormatTests(unittest.TestCase):
    def check_links(self, text):
        html = markdown.markdown('## Updates from Rust Community\n\n' + text)
        links = extract_links('draft.md', html)
        errors, warnings = diagnostics.drain_errors_and_warnings()
        self.assertEqual(errors, [])
        return links, warnings

    def test_description_outside_link(self):
        links, warnings = self.check_links('* [Project](https://example.org/): A description')
        self.assertEqual(links, ['https://example.org'])
        self.assertEqual(len(warnings), 1)
        self.assertIn('https://example.org/', warnings[0])

    def test_standalone_link(self):
        _, warnings = self.check_links('### Rust Walkthroughs\n\n[Example](https://example.org/)')
        self.assertEqual(len(warnings), 1)
        self.assertIn('list item', warnings[0])

    def test_expected_formats(self):
        for text in (
            '* [Project: A description](https://example.org/)',
            '* [video] [Example](https://example.org/)',
            '* [Example](https://example.org/)\n\n* [Another](https://example.org/2)',
            'See [this announcement](https://example.org/) for details.',
            '## Other section\n\n[Example](https://example.org/)',
        ):
            with self.subTest(text=text):
                _, warnings = self.check_links(text)
                self.assertEqual(warnings, [])
