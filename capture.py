"""Renode capture sequence for the text adventure (not yet run).

Run from xous-dev-toolkit:
    python3 scripts/renode_capture.py --app zork --script ../precursor-zork/capture.py

Contract: run(ctl, outdir) -> number of failed steps. The app is already launched.
"""
import os


def run(ctl, outdir) -> int:
    failures = 0

    def shot(name):
        nonlocal failures
        if not ctl.try_screenshot(os.path.join(outdir, name)):
            failures += 1

    shot("01_start.png")
    ctl.inject_line("take key")
    ctl.sleep(1.0)
    ctl.inject_line("n")
    ctl.sleep(1.0)
    shot("02_library.png")
    ctl.inject_line("take book")
    ctl.inject_line("inventory")
    ctl.sleep(1.0)
    shot("03_inventory.png")
    ctl.timed_key("F1", after=1.0)         # help text
    shot("04_help.png")
    ctl.timed_key("F4", after=1.0)         # leave the app
    return failures
