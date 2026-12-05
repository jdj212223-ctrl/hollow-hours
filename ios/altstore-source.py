#!/usr/bin/env python3
"""Writes the AltStore source (altstore.json) for one release.

Usage: python3 ios/altstore-source.py <version e.g. 6.1.103> <build e.g. 103> <date ISO> <ipa size in bytes> <ipa URL> > altstore.json
The version and build must match the .ipa's CFBundleShortVersionString / CFBundleVersion (the ios job stamps them).
Add it in AltStore: Sources -> + -> https://github.com/jdj212223-ctrl/hollow-hours/releases/latest/download/altstore.json
"""
import json, sys

version, build, date, size, url = sys.argv[1:6]
raw = "https://raw.githubusercontent.com/jdj212223-ctrl/hollow-hours/main"
about = ("A small horror game where the characters are real AIs. A family of AIs lives in a cozy house, "
         "and something is spreading through it. Talk to them, keep them safe, and survive the night.")
source = {
    "name": "Hollow Hours",
    "identifier": "io.github.jdj212223-ctrl.hollowhours.source",
    "subtitle": "A small horror game where the characters are real AIs.",
    "description": about,
    "iconURL": f"{raw}/ios/AppIcon76x76@2x.png",
    "website": "https://github.com/jdj212223-ctrl/hollow-hours",
    "tintColor": "#E0604A",
    "apps": [{
        "name": "Hollow Hours",
        "bundleIdentifier": "io.github.jdj212223-ctrl.hollowhours",
        "developerName": "jdj212223-ctrl",
        "subtitle": "The characters are real AIs.",
        "localizedDescription": about + "\n\nTouch controls, controllers work too.",
        "iconURL": f"{raw}/ios/AppIcon76x76@2x.png",
        "tintColor": "#E0604A",
        "category": "games",
        "versions": [{
            "version": version,
            "buildVersion": build,
            "date": date,
            "localizedDescription": f"Hollow Hours {version}. Full notes on the GitHub release page.",
            "downloadURL": url,
            "size": int(size),
            "minOSVersion": "14.0",
        }],
        "appPermissions": {"entitlements": [], "privacy": {}},
    }],
    "news": [],
}
json.dump(source, sys.stdout, indent=2)
print()
