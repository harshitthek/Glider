"""Run with python -B tests-web/desktop_ui.py after npm run build.

Requires an existing Python Playwright installation and Microsoft Edge.
Serve only the local bundle and intercept Tauri calls before the app starts.
"""

import unittest
from pathlib import Path
from urllib.parse import urlsplit

from playwright.sync_api import expect, sync_playwright


DIST = Path(__file__).resolve().parents[1] / "dist"
ORIGIN = "http://gliscor.test"
BRIDGE = """
window.isTauri = true;
window.state = {
  settings: {left: 'brightness', right: 'volume', width: 12, sensitivity: 3,
    reverse: false, startup: false, remember_live: false, indicator: true,
    hold: false, typing_ms: 0},
  status: 'Touchpad connected', live: true, reading: false, volume: 40,
  brightness: 70, muted: false, hold_available: false, recovery: false,
  touches: [], edge: null, error: null
};
window.writes = [];
window.__TAURI_INTERNALS__ = {invoke: async (cmd, args) => {
  if (cmd === 'snapshot') {
    if (window.offline) throw Error('Disconnected');
    return structuredClone(state);
  }
  writes.push([cmd, args]);
  if (cmd === 'set_live') state.live = args.live;
  else if (cmd === 'save_settings') {
    if (window.failSave) throw 'Could not save settings';
    state.settings = args.settings;
    if (args.recover) state.recovery = false;
  } else throw Error('Unexpected command ' + cmd);
  return structuredClone(state);
}};
"""


def serve(route):
    url = urlsplit(route.request.url)
    path = (DIST / (url.path.lstrip("/") or "index.html")).resolve()
    if url.netloc != "gliscor.test" or not path.is_relative_to(DIST) or not path.is_file():
        return route.abort()
    route.fulfill(path=path)


class DesktopUI(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        if not (DIST / "index.html").exists():
            raise RuntimeError("Build the frontend first with npm run build")
        pw = sync_playwright().start()
        cls.addClassCleanup(pw.stop)
        cls.browser = pw.chromium.launch(channel="msedge", headless=True)
        cls.addClassCleanup(cls.browser.close)

    def setUp(self):
        self.page = self.browser.new_page(viewport={"width": 920, "height": 630})
        self.addCleanup(self.page.close)
        self.page.route("**/*", serve)
        self.page.set_default_navigation_timeout(45000)
        self.page.set_default_timeout(10000)

    def open_desktop(self):
        self.page.add_init_script(BRIDGE)
        self.page.goto(ORIGIN)
        self.levels = self.page.locator(".channel output")
        expect(self.levels).to_have_text(["70%", "40%"])

    def button(self, name):
        return self.page.get_by_role("button", name=name, exact=True)

    def test_levels_and_contacts_recover_without_sending_commands(self):
        self.open_desktop()
        self.page.evaluate("Object.assign(state, {reading:true, brightness:null, muted:true})")
        expect(self.levels).to_have_text(["…", "40%"])
        expect(self.page.locator(".channel.right h2")).to_contain_text("Muted")
        expect(self.page.locator(".channel.left [aria-live=polite]")).to_have_text("Checking brightness.")
        self.page.evaluate("state.reading = false")
        expect(self.levels).to_have_text(["—", "40%"])
        expect(self.page.locator(".rail.left .lit")).to_have_count(0)
        self.page.evaluate("""Object.assign(state, {brightness:0, volume:100,
          touches:[{id:1,x:0.01,y:0.4},{id:2,x:0.8,y:0.8}]})""")
        expect(self.levels).to_have_text(["0%", "100%"])
        expect(self.page.locator(".contact")).to_have_count(2)
        expect(self.page.locator(".coords")).to_have_text("Lift all fingers")
        expect(self.page.locator(".scan")).to_have_count(0)
        self.page.evaluate("Object.assign(state, {brightness:71, touches:[], muted:false})")
        expect(self.levels).to_have_text(["71%", "100%"])
        expect(self.page.locator(".contact")).to_have_count(0)
        self.assertEqual(self.page.evaluate("writes"), [])

    def test_late_live_snapshot_cannot_undo_a_pause(self):
        self.check_pause_with_delayed_snapshot(fails=False)

    def test_late_live_error_cannot_disconnect_a_successful_pause(self):
        self.check_pause_with_delayed_snapshot(fails=True)

    def check_pause_with_delayed_snapshot(self, fails):
        self.open_desktop()
        # Hold one in-flight Live read across the pause. Block the next poll
        # so a stale render cannot be hidden by a subsequent good snapshot.
        self.page.evaluate("""() => {
          const bridge = window.__TAURI_INTERNALS__;
          const invoke = bridge.invoke;
          bridge.invoke = (cmd, args) => {
            if (cmd !== 'snapshot') return invoke(cmd, args);
            const before = structuredClone(state);
            return new Promise((resolve, reject) => {
              if (!window.releaseLive) window.releaseLive = fails =>
                fails ? reject(Error('Old snapshot failed')) : resolve(before);
              else window.nextPoll = true;
            });
          };
        }""")
        self.page.wait_for_function("!!window.releaseLive")
        self.button("Preview").click()
        expect(self.button("Preview")).to_have_attribute("aria-pressed", "true")
        self.page.evaluate("fails => window.releaseLive(fails)", fails)
        self.page.wait_for_function("window.nextPoll === true")
        expect(self.button("Preview")).to_have_attribute("aria-pressed", "true")
        expect(self.button("Live")).to_be_enabled()
        self.assertEqual(self.page.evaluate("writes"), [["set_live", {"live": False}]])

    def start_pause_with_overlapping_read(self):
        self.open_desktop()
        self.page.evaluate("""() => {
          const bridge = window.__TAURI_INTERNALS__;
          const invoke = bridge.invoke;
          bridge.invoke = (cmd, args) => {
            if (cmd === 'set_live') {
              return new Promise((resolve, reject) => {
                window.finishPause = async fail => {
                  const paused = await invoke(cmd, args);
                  if (fail) reject('Could not save startup mode');
                  else resolve(paused);
                };
              });
            }
            if (cmd !== 'snapshot' || !window.finishPause) return invoke(cmd, args);
            if (!window.finishRead) {
              const live = structuredClone(state);
              return new Promise((resolve, reject) => {
                window.finishRead = fail => fail ? reject(Error('Read failed')) : resolve(live);
              });
            }
            // Only a read explicitly restarted after a failed pause can recover the view.
            if (window.allowRefresh) return invoke(cmd, args);
            return new Promise(() => {});
          };
        }""")
        self.button("Preview").click()
        self.page.wait_for_function("!!window.finishRead")

    def test_pause_failure_refreshes_before_the_old_live_read_returns(self):
        self.start_pause_with_overlapping_read()
        self.page.evaluate("window.allowRefresh = true; window.finishPause(true)")
        expect(self.page.locator("footer .note")).to_contain_text("Could not save startup mode")
        expect(self.button("Preview")).to_have_attribute("aria-pressed", "true")
        self.page.evaluate("window.allowRefresh = false; window.finishRead(false)")
        expect(self.button("Preview")).to_have_attribute("aria-pressed", "true")
        self.assertEqual(self.page.evaluate("writes"), [["set_live", {"live": False}]])

    def test_successful_pause_clears_a_read_error_during_the_command(self):
        self.start_pause_with_overlapping_read()
        self.page.evaluate("window.finishRead(true)")
        expect(self.page.locator("footer .note")).to_contain_text("Cannot reach")
        self.page.evaluate("window.finishPause(false)")
        expect(self.button("Preview")).to_have_attribute("aria-pressed", "true")
        expect(self.button("Live")).to_be_enabled()
        self.assertEqual(self.page.evaluate("writes"), [["set_live", {"live": False}]])

    def test_failed_save_preserves_draft_and_retry_applies_once(self):
        self.open_desktop()
        self.button("Windows settings").click()
        hold = self.page.get_by_role("switch", name="Hold pointer during swipes")
        expect(hold).to_be_disabled()
        self.page.evaluate("state.hold_available = true")
        hold.check()
        self.page.get_by_role("slider", name="Pause after typing").press("End")
        apply = self.page.locator("dialog.preferences").get_by_role("button", name="Apply changes")
        self.page.evaluate("window.failSave = true")
        apply.click()
        expect(self.page.locator("dialog [role=alert]")).to_have_text("Could not save settings")
        expect(hold).to_be_checked()
        self.assertFalse(self.page.evaluate("state.settings.hold"))
        self.page.evaluate("window.failSave = false")
        apply.click()
        expect(self.page.locator("dialog.preferences")).not_to_be_visible()
        writes = self.page.evaluate("writes")
        self.assertEqual([cmd for cmd, _ in writes], ["save_settings", "save_settings"])
        self.assertEqual(writes[0], writes[1])
        self.assertEqual(writes[1][1]["settings"]["typing_ms"], 1500)
        self.assertTrue(writes[1][1]["settings"]["hold"])
        self.assertFalse(writes[1][1]["recover"])

    def test_pause_disconnect_and_explicit_settings_recovery(self):
        self.open_desktop()
        self.button("Preview").click()
        expect(self.button("Preview")).to_have_attribute("aria-pressed", "true")
        self.page.evaluate("window.offline = true")
        expect(self.button("Live")).to_be_disabled()
        expect(self.page.locator("footer .note")).to_contain_text("Cannot reach")
        self.page.evaluate("state.recovery = true; window.offline = false")
        expect(self.button("Recover settings")).to_be_enabled()
        expect(self.button("Live")).to_be_disabled()
        self.button("Recover settings").click()
        self.button("Cancel").click()
        self.assertEqual(self.page.evaluate("writes"), [["set_live", {"live": False}]])
        self.button("Recover settings").click()
        self.button("Back up and replace").click()
        expect(self.button("Live")).to_be_enabled()
        self.assertEqual(self.page.evaluate("writes.map(([cmd]) => cmd)"), ["set_live", "save_settings"])
        self.assertTrue(self.page.evaluate("writes[1][1].recover"))
        self.assertFalse(self.page.evaluate("state.live"))

    def test_browser_preview_center_crossing_and_lift(self):
        self.page.goto(ORIGIN)
        pad = self.page.locator(".pad.demo")
        box = pad.bounding_box()
        levels = self.page.locator(".channel output")
        for start, expected in [(0.5, "50%"), (0.02, "80%")]:
            x = box["x"] + box["width"] * 0.02
            self.page.mouse.move(box["x"] + box["width"] * start, box["y"] + box["height"] * 0.75)
            self.page.mouse.down()
            self.page.mouse.move(x, box["y"] + box["height"] * 0.25)
            self.page.mouse.up()
            expect(levels).to_have_text([expected, "50%"])
            expect(self.page.locator(".contact")).to_have_count(0)


if __name__ == "__main__":
    unittest.main(verbosity=2)
