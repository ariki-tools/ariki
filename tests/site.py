"""Integration tests for the staged Cloudflare Pages directory. No network required."""

import csv
import json
import re
import sys
import unittest
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import unquote, urljoin, urlsplit
from xml.etree import ElementTree

HOST = "https://ariki.tools"
BEACON = "https://static.cloudflareinsights.com/beacon.min.js"
ROOT = Path(sys.argv[1]) if __name__ == "__main__" else Path("site")


class Page(HTMLParser):
    def __init__(self, path):
        super().__init__()
        self.tags = []
        self.table_rows = []
        self.in_row = False
        self.context = ""
        self.text = {}
        self.feed(path.read_text())
        self.close()

    def handle_starttag(self, tag, attrs):
        self.tags.append((tag, dict(attrs)))
        if tag == "tr":
            self.in_row = True
            self.table_rows.append([])
        if self.in_row and tag == "a":
            self.table_rows[-1].append(dict(attrs).get("href"))
        if tag in ("script", "title", "h1", "pre", "code"):
            self.context = tag

    def handle_endtag(self, tag):
        if tag == "tr":
            self.in_row = False
        if tag == self.context:
            self.context = ""

    def handle_data(self, data):
        self.text.setdefault(self.context, []).append(data)
        if self.in_row and data.strip():
            self.table_rows[-1].append(data.strip())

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
        guide = "/es/llms.txt" if lang == "es" else "/llms.txt"
        page.one("link", rel="alternate", type="text/plain", href=guide)
        page.one("link", rel="canonical", href=HOST + route)
        base = route.removeprefix("/es") if lang == "es" else route
        og_title = page.one("meta", property="og:title")["content"]
        self.assertIn(og_title, (title, title.split(" | ")[0]))
        for key, value in {"description": desc, "url": HOST + route,
                           "site_name": "Ariki"}.items():
            page.one("meta", property="og:" + key, content=value)
        if base in ("/", "/name/", "/releases/", "/history/"):
            for locale, path in (("en", base), ("es", "/es" + base), ("x-default", base)):
                page.one("link", rel="alternate", hreflang=locale, href=HOST + path)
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
            self.assertIn(unquote(url.fragment), self.pages[url.path].values("id"), link)

    def test_first_visit(self):
        for base in ("/", "/es/"):
            with self.subTest(base=base):
                home = self.pages[base]
                home.one("h1")
                headline = "".join(home.text["h1"]).strip()
                self.assertTrue(headline)
                self.assertIn(headline, "".join(home.text["title"]))
                self.assertIn(headline, home.one("meta", property="og:title")["content"])
                home.one("a", href="#dogfood")
                for attr in ({"property": "og:image:alt"}, {"name": "twitter:image:alt"}):
                    self.assertIn(headline, home.one("meta", **attr)["content"])
                home.one("a", href=base + "docs/getting-started/quickstart/")
                home.one("a", href="https://github.com/ariki-tools/ariki/blob/main/CONTRIBUTING.md", hreflang="en")
                self.assertIn("ariki check", home.text["code"])

    def test_guide_tasks(self):
        for base, anchor in (("/", "choose-your-next-step"), ("/es/", "elegir-el-siguiente-paso")):
            with self.subTest(base=base):
                route = base + "docs/reference/commands/"
                home, reference = self.pages[base], self.pages[route]
                home.one("a", href=route + "#" + anchor)
                reference.one("h2", id=anchor)
                for term in ("ariki guide --task history", "ariki stats --current-checkout", "--git-phases"):
                    self.assertIn(term, home.text["code"])
                for task in ("change", "resume", "history", "hooks", "impact"):
                    self.assertIn(task, reference.text["code"])
                for term in ("schema", "1", "task", "state", "action", "advice", "clean", "checkout_stats",
                             "ariki handoff --base BASE < report.json", "ariki ci --fresh --base BASE",
                             "ariki stats --git-phases --current-checkout"):
                    self.assertIn(term, reference.text["code"])
                project = "https://github.com/ariki-tools/ariki/"
                for path in ("pull/107", "blob/main/tests/stats.rs", "blob/main/tests/guide.rs"):
                    reference.one("a", href=project + path)
                guide = (ROOT / base[1:] / "llms.txt").read_text()
                self.assertIn("ariki guide --task history --json", guide)

    def test_choose_tools(self):
        for base, anchor, hook in (
            ("/", "tools", "review-git-hooks-before-installation"),
            ("/es/", "herramientas", "revisa-los-hooks-de-git-antes-de-instalar"),
        ):
            with self.subTest(base=base):
                home = self.pages[base]
                route = base + "docs/getting-started/install/"
                self.assertIn(route + "#" + anchor, home.values("href"))
                home.one("a", href=base + "docs/troubleshooting/#" + hook)
                page = self.pages[route]
                page.one("h2", id=anchor)
                groups = [attrs for tag, attrs in page.tags if tag == "details" and
                          "tool-group" in attrs.get("class", "").split()]
                self.assertGreaterEqual(len(groups), 5)
                commands = page.values("data-code")
                self.assertLess(commands.index("ariki setup"), commands.index("ariki setup --yes"))
                self.assertIn("ariki ci --strict --json", page.text["code"])
                self.assertIn("ariki doctor", page.text["code"])

    def test_social_preview(self):
        brand = Path(__file__).resolve().parents[1] / "brand"
        headline = "".join(self.pages["/"].text["h1"]).strip()
        self.assertIn(headline, (brand / "social-preview.html").read_text())
        self.assertEqual((brand / "social-preview.png").read_bytes(),
                         (ROOT / "assets/social-preview.png").read_bytes())

    def test_name_pages(self):
        for base in ("/", "/es/"):
            target = base + "name/"
            self.assertIn(target, self.pages)
            for route in (base, base + "docs/"):
                self.assertIn(target, self.pages[route].values("href"))
            self.assertIn(base + "docs/", self.pages[target].values("href"))

    def test_translations_and_release(self):
        english = {path for path in self.pages if not path.startswith("/es/")}
        spanish = {path.removeprefix("/es") for path in self.pages if path.startswith("/es/")}
        self.assertEqual(english, spanish)
        manifest = Path(__file__).resolve().parents[1] / "Cargo.toml"
        version = re.search(r'^version = "([^"]+)"', manifest.read_text(), re.M)[1]
        for base in ("/", "/es/"):
            self.pages[base + "docs/"].one("a", id="config", href=base + "docs/reference/configuration/")
            history = base + "docs/changelog/"
            self.assertIn(history, self.pages[base].values("href"))
            self.assertIn("Ariki " + version, " ".join(self.pages[base].text[""]))
            self.assertIn(version + " ·", " ".join(self.pages[history].text[""]))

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
            payload = (ROOT / route[1:]).read_bytes()
            self.assertLessEqual(len(payload), 4608, route)
            guide = payload.decode("utf-8")
            self.assertTrue(guide.startswith("# Ariki\n\n> "), route)
            self.assertNotRegex(guide, r"\b\d+\.\d+\.\d+\b", route)
            links = re.findall(r"\]\(([^)]+)\)", guide)
            self.assertTrue(links)
            self.assertEqual(len(links), len(set(links)), route)
            for term in ("ariki check --stage", "ariki guard --json", "ariki ci --strict --json",
                         "ariki doctor --hooks", "ariki handoff --base", "--health-details", "skipped", "unavailable"):
                self.assertIn(term, guide, route)
            for link in links:
                self.check_link(route, link)

    def test_guides_start_with_a_task_and_index_local_documentation(self):
        for base in ("/", "/es/"):
            guide = (ROOT / base[1:] / "llms.txt").read_text()
            sections = guide.split("\n## ")
            with self.subTest(base=base):
                self.assertGreaterEqual(len(sections), 3)
                for command in ("ariki guide", "ariki check --stage"):
                    self.assertIn(command, sections[1])
                queue, impact = "ariki run --resource tests --", "ariki graph impact"
                for task in (queue, impact):
                    self.assertEqual(guide.count(task), 1)
                self.assertFalse(any(queue in section and impact in section for section in sections))
                links = re.findall(r"^- \[[^\]]+\]\(([^)]+)\)", sections[2], re.M)
                expected = {HOST + route for route in self.pages if route.startswith(base + "docs/")}
                self.assertTrue(expected)
                self.assertCountEqual(expected, links)
                self.assertIn(HOST + base + "docs/changelog/", links)
                for target in ("getting-started/install/", "reference/guard-rules/", "guides/local-ci/"):
                    self.assertIn(base + "docs/" + target, self.pages[base + "docs/"].values("href"))

    def test_measurement_navigation(self):
        for base in ("/", "/es/"):
            with self.subTest(base=base):
                home = self.pages[base]
                releases = self.pages[base + "releases/"]
                history = self.pages[base + "history/"]
                other, lang = ("/es/", "es") if base == "/" else ("/", "en")
                releases.one("a", href=other + "releases/", lang=lang)
                history.one("a", href=other + "history/", lang=lang)
                home.one("a", href=base + "releases/")
                releases.one("a", href=base + "history/")
                history.one("a", href=base + "releases/")
                releases.one("a", href=base + "#dogfood")
                self.assertNotIn("table", [tag for tag, _ in home.tags])
                self.assertNotIn(base + "history/", home.values("href"))
                for page in (home, releases):
                    self.assertIn("download", page.one("a", href="/assets/releases.csv"))
                    self.assertTrue({"commit", "scores", "tests"}.isdisjoint(page.values("id")))
                    links = page.values("src") + page.values("href")
                    for link in links:
                        self.assertNotIn(urlsplit(urljoin(HOST + base, link)).path, (
                            "/assets/history.js", "/assets/history-data.js", "/assets/history.csv"))
                self.assertIn("download", history.one("a", href="/assets/history.csv"))
                history.one("script", type="module", src="/assets/history.js")

    def check_release_table(self, base, rows):
        page = self.pages[base + "releases/"]
        page.one("table")
        self.assertEqual(len(page.table_rows), len(rows) + 1)
        for row, cells in zip(rows, page.table_rows[1:]):
            self.assertRegex(row["sha"], r"^[a-f0-9]{40}$")
            link = "https://github.com/ariki-tools/ariki/commit/" + row["sha"]
            page.one("a", href=link)
            lines = format(int(row["loc"]), ",")
            score = format(float(row["score"]), ".5f")
            if base == "/es/":
                lines, score = lines.replace(",", "."), score.replace(".", ",")
            self.assertEqual(cells, [link, row["ref"], lines, score, row["declared"]])

    def test_release_growth(self):
        with (ROOT / "assets/releases.csv").open() as source:
            rows = list(csv.DictReader(source))
        self.assertEqual(len(rows), 30)
        self.assertEqual({r["km"] for r in rows}, {"0.55.0"})
        self.assertEqual({r["config"] for r in rows}, {"3fc83730a8897d7aae76e62c0f1fcc0f667edd7e"})
        self.assertEqual(len({r["sha"] for r in rows}), len(rows))
        versions = [tuple(map(int, r["ref"][1:].split("."))) for r in rows]
        self.assertEqual(versions, sorted(set(versions)))
        self.assertEqual([versions[0], versions[-1]], [(0, 5, 0), (0, 24, 1)])
        self.assertEqual([(r["loc"], r["declared"]) for r in (rows[0], rows[-1])],
                         [("8293", "180"), ("17786", "536")])
        scores = [float(r["score"]) for r in rows]
        self.assertTrue(all(98 < s <= 100 for s in scores))
        drops = [a - b for a, b in zip(scores, scores[1:]) if a > b]
        self.assertEqual(len(drops), 3)
        self.assertLess(max(drops), 0.002)
        for route in ("/", "/es/"):
            with self.subTest(route=route):
                page = self.pages[route]
                self.check_release_table(route, rows)
                page.one("section", id="dogfood", **{"aria-labelledby": "growth-title"})
                for key, start, span in (("score", 95, 5), ("loc", 0, 20000)):
                    line = page.one("polyline", id="growth-" + key)
                    points = [(62 + 10 * i, 100 - 84 * (float(r[key]) - start) / span)
                              for i, r in enumerate(rows)]
                    self.assertTrue(all(16 <= y <= 100 for _, y in points))
                    self.assertEqual(line["points"].split(), [f"{x:.2f},{y:.2f}" for x, y in points])

    def test_history_snapshot(self):
        self.assertTrue((ROOT / "assets/history-data.js").is_file())
        with (ROOT / "assets/history.csv").open() as source:
            history = list(csv.DictReader(source))
        self.assertEqual(len(history), 49)
        self.assertEqual(len({row["commit"] for row in history}), 49)
        self.assertEqual([row["commit"][:7] for row in (history[0], history[-1])],
                         ["480619d", "e8e627f"])
        self.assertEqual(sum(int(r["infra_findings"]) for r in history), 0)
        self.assertEqual(sum(int(r["fix"]) for r in history), 8)
        self.assertEqual(sum(int(r["security_fix"]) for r in history), 1)
        self.assertEqual([history[i]["rust_tests"] for i in (1, -1)], ["47", "180"])
        for row in history:
            self.assertRegex(row["commit"], r"^[a-f0-9]{40}$")
        for route in ("/", "/es/"):
            with self.subTest(route=route):
                self.check_chart(self.pages[route + "history/"], history[1:])

    def check_chart(self, page, rows):
        page.one("input", id="commit", min="2", max=str(len(rows) + 1))
        scores = page.one("polyline", id="scores")["points"].split()
        tests = page.one("polyline", id="tests")["points"].split()
        repairs = [int(p["cx"]) for t, p in page.tags if p.get("class") == "repair"]
        self.assertEqual(len(scores), len(rows))
        self.assertEqual(len(tests), len(rows))
        expected = []
        for i, row in enumerate(rows):
            x = 38 + 6 * i
            score_y = 130 - (float(row["score"]) - 97) * 60
            count_y = 224 - int(row["rust_tests"]) * 0.32
            self.assertEqual(scores[i], f"{x},{score_y:.3f}")
            self.assertEqual(tests[i], f"{x},{count_y:.3f}")
            if row["security_fix"] == "1":
                self.assertTrue(page.one("path", **{"class": "security"})["d"].startswith(f"M{x} "))
            elif row["fix"] == "1":
                expected.append(x)
        self.assertEqual(repairs, expected)

    def test_automatic_beacon(self):
        headers = (ROOT / "_headers").read_text()
        policy = re.search(r"Content-Security-Policy: (.+)", headers)[1]
        rules = [part.split() for part in policy.split(";")]
        script_src = next(r for r in rules if r[0] == "script-src")
        for token in ("'self'", BEACON, BEACON + "/"):
            self.assertIn(token, script_src)
        self.assertIn(["connect-src", "'self'"], rules)
        self.assertNotIn("no-transform", headers)
        for route, page in self.pages.items():
            with self.subTest(route=route):
                scripts = [p for t, p in page.tags if t == "script" and "src" in p]
                srcs = [urljoin(HOST + route, p["src"]) for p in scripts]
                for src in srcs:
                    self.assertTrue(
                        src.startswith(HOST + "/_astro/") or src.startswith(HOST + "/assets/"),
                        src,
                    )
                archive = route in ("/history/", "/es/history/")
                scripts = [urlsplit(src).path for src in srcs]
                self.assertEqual(scripts.count("/assets/history.js"), int(archive))
                if "scores" in page.values("id"):
                    self.assertTrue(archive)


if __name__ == "__main__":
    unittest.main(argv=[sys.argv[0]])
