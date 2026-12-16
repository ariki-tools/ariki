"""Integration tests for the staged Cloudflare Pages directory. No network required."""

import json
import re
import sys
import unittest
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import urljoin, urlsplit
from xml.etree import ElementTree

HOST = "https://ariki.tools"
BEACON = "https://static.cloudflareinsights.com/beacon.min.js"
ROOT = Path(sys.argv[1]) if __name__ == "__main__" else Path("site")


class Page(HTMLParser):
    def __init__(self, path):
        super().__init__()
        self.tags = []
        self.context = ""
        self.text = {}
        self.feed(path.read_text())
        self.close()

    def handle_starttag(self, tag, attrs):
        self.tags.append((tag, dict(attrs)))
        if tag in ("script", "title", "pre", "code"):
            self.context = tag

    def handle_endtag(self, tag):
        if tag == self.context:
            self.context = ""

    def handle_data(self, data):
        self.text.setdefault(self.context, []).append(data)

    def values(self, key):
        return [props[key] for _, props in self.tags if key in props]

    def one(self, tag, **attrs):
        matches = [p for t, p in self.tags if t == tag and attrs.items() <= p.items()]
        if len(matches) != 1:
            raise ValueError(f"Expected one {tag} {attrs}, found {len(matches)}")
        return matches[0]


def route_for(path):
    return "/" + path.relative_to(ROOT).as_posix().removesuffix("index.html")


class PublishedSite(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.pages = {route_for(p): Page(p) for p in ROOT.rglob("index.html")}

    def test_localized_metadata(self):
        titles, descriptions = set(), set()
        for route, page in self.pages.items():
            with self.subTest(route=route):
                page.one("h1")
                title = page.text["title"][0]  # Later titles describe SVGs.
                desc = page.one("meta", name="description")["content"]
                self.assertIn("Ariki", title)
                self.assertTrue(desc.strip())
                titles.add(title)
                descriptions.add(desc)
                self.check_metadata(route, page, title, desc)
        self.assertEqual(len(titles), len(self.pages))
        self.assertEqual(len(descriptions), len(self.pages))

    def check_metadata(self, route, page, title, desc):
        lang = "es" if route.startswith("/es/") else "en"
        page.one("html", lang=lang)
        page.one("link", rel="canonical", href=HOST + route)
        base = route.removeprefix("/es") if lang == "es" else route
        for locale, path in (("en", base), ("es", "/es" + base), ("x-default", base)):
            page.one("link", rel="alternate", hreflang=locale, href=HOST + path)
        for key, value in {"title": title, "description": desc, "url": HOST + route,
                           "site_name": "Ariki"}.items():
            page.one("meta", property="og:" + key, content=value)
        page.one("script", type="application/ld+json")
        schema = json.loads("".join(page.text["script"]))
        self.assertEqual((schema["url"], schema["inLanguage"], schema["name"], schema["description"]),
                         (HOST + route, lang, title, desc))

    def test_brand_and_links(self):
        for route, page in self.pages.items():
            with self.subTest(route=route):
                self.assertNotRegex(" ".join(page.text[""]), r"(?<![\w./-])ariki\b(?![-/]|\.tools)")
                self.assertEqual(len(page.values("id")), len(set(page.values("id"))))
                for link in page.values("src") + page.values("href"):
                    self.check_link(route, link)
                self.check_link(route, page.one("meta", property="og:image")["content"])

    def check_link(self, route, link):
        url = urlsplit(urljoin(HOST + route, link))
        self.assertEqual(url.scheme, "https", link)
        if url.hostname != "ariki.tools":
            return
        self.assertFalse(url.path.endswith("index.html"), link)
        if url.path not in self.pages:
            self.assertTrue((ROOT / url.path.lstrip("/")).is_file(), link)
        if url.fragment:
            self.assertIn(url.fragment, self.pages[url.path].values("id"), link)

    def test_discovery(self):
        sitemap = ElementTree.parse(ROOT / "sitemap.xml")
        urls = [node.text for node in sitemap.findall(".//{*}loc")]
        self.assertTrue({"/", "/es/", "/docs/", "/es/docs/"} <= self.pages.keys())
        self.assertCountEqual(urls, [HOST + route for route in self.pages])
        robots = (ROOT / "robots.txt").read_text()
        self.assertIn("Sitemap: " + HOST + "/sitemap.xml", robots)
        self.assertNotIn("Disallow:", robots)
        Page(ROOT / "404.html").one("meta", name="robots", content="noindex")

    def test_assistant_guides(self):
        for route in ("/llms.txt", "/es/llms.txt"):
            guide = (ROOT / route[1:]).read_text()
            links = re.findall(r"\]\(([^)]+)\)", guide)
            self.assertTrue(links)
            self.assertIn("ariki check --stage", guide)
            for link in links:
                self.check_link(route, link)

    def test_automatic_beacon(self):
        headers = (ROOT / "_headers").read_text()
        policy = re.search(r"Content-Security-Policy: (.+)", headers)[1]
        rules = [part.split() for part in policy.split(";")]
        self.assertIn(["script-src", "'self'", BEACON, BEACON + "/"], rules)
        self.assertIn(["connect-src", "'self'"], rules)
        self.assertNotIn("unsafe-inline", policy)
        self.assertNotIn("no-transform", headers)
        for route, page in self.pages.items():
            with self.subTest(route=route):
                scripts = [p for t, p in page.tags if t == "script" and "src" in p]
                self.assertEqual([urljoin(HOST + route, p["src"]) for p in scripts],
                                 [HOST + "/assets/site.js"])
                self.assertEqual(len(page.text.get("script", [])), 1)
                self.assertFalse(page.values("style"))
                self.assertNotIn("style", [t for t, _ in page.tags])


if __name__ == "__main__":
    unittest.main(argv=[sys.argv[0]])
