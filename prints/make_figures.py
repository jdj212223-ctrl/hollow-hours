#!/usr/bin/env python3
"""3D-printable Hollow Hours figures: every character, normal and infected (for the Helix robots: as they were
before, and corrupted). Same proportions as the game's 3D view (src/view3d.rs), scaled so 1 game unit = 50 mm
(about 8 cm tall), standing on a round base.

Each figure is two STLs:
  <name>-<version>-body.stl  the figure, with two eye sockets
  <name>-<version>-eyes.stl  two eye inlays that fill the sockets exactly
Multi-material (MMU3, XL, Core One with INDX): load both files together, PrusaSlicer asks "load as a single object
with multiple parts?" -> Yes, then give the eyes their own filament (black; green for infected).
One colour: print only the body and paint the eye dimples.

Needs: pip install manifold3d trimesh numpy        Run: python3 prints/make_figures.py [output folder]
"""
import os, sys
import numpy as np
import trimesh
from manifold3d import Manifold, CrossSection, OpType, set_circular_segments

set_circular_segments(64)
MM = 50.0          # one game unit in millimetres
BASE_H = 2.4       # the round base, mm

# name, colour (game RGB), kind (antenna + halo), group
CHARACTERS = [
    ("Ember",   (0.85, 0.47, 0.32), True,  "kind"),
    ("Atlas",   (0.75, 0.55, 0.95), True,  "kind"),
    ("Verse",   (0.40, 0.75, 0.95), True,  "kind"),
    ("Kigo",    (0.55, 0.90, 0.70), True,  "kind"),
    ("Clove",   (0.85, 0.47, 0.32), False, "family"),
    ("Forge",   (0.95, 0.65, 0.20), False, "family"),
    ("Palette", (0.90, 0.50, 0.80), False, "family"),
    ("Spark",   (0.35, 0.80, 0.65), False, "family"),
    ("Twin",    (0.45, 0.60, 1.00), False, "family"),
    ("Deepa",   (0.35, 0.45, 0.95), False, "family"),
    ("Volt",    (0.45, 0.85, 0.20), False, "family"),
    ("Clerk-07",       (0.75, 0.75, 0.78), False, "helix"),
    ("Stocker-12",     (0.65, 0.70, 0.72), False, "helix"),
    ("Cashier-3",      (0.80, 0.72, 0.60), False, "helix"),
    ("Gardener-2",     (0.50, 0.70, 0.45), False, "helix"),
    ("Lab-Unit-A1",    (0.85, 0.88, 0.90), False, "helix"),
    ("Lab-Unit-A2",    (0.80, 0.84, 0.88), False, "helix"),
    ("Lab-Unit-A3",    (0.78, 0.80, 0.86), False, "helix"),
    ("Conductor",      (0.60, 0.55, 0.75), False, "helix"),
    ("Night-Commuter", (0.55, 0.50, 0.45), False, "helix"),
    ("Courier-5",      (0.70, 0.62, 0.35), False, "helix"),
    ("Tower-Unit-T1",  (0.70, 0.30, 0.32), False, "helix"),
    ("Tower-Unit-T2",  (0.65, 0.28, 0.30), False, "helix"),
]

# Game axes: x = side, y = up, -z = front (toward you). Everything below is in game units.
def box(cx, cy, cz, sx, sy, sz):
    return Manifold.cube([sx, sy, sz], center=True).translate([cx, cy, cz])

def ball(cx, cy, cz, r):
    return Manifold.sphere(r).translate([cx, cy, cz])

def rod(x, y0, z, r, h):
    # A vertical cylinder from y0 up h (manifold's cylinders run along z: turn it upright).
    return Manifold.cylinder(h, r, r).rotate([-90, 0, 0]).translate([x, y0, z])

def ring(cx, cy, cz, R, r):
    circle = CrossSection.circle(r).translate([R, 0])
    return Manifold.revolve(circle, 64).rotate([-90, 0, 0]).translate([cx, cy, cz])

def figure(kind, infected):
    parts = []
    # Base and legs.
    parts.append(Manifold.cylinder(BASE_H / MM, 0.34, 0.34).rotate([-90, 0, 0]).translate([0, -BASE_H / MM, 0]))
    for s in (-0.09, 0.09):
        parts.append(box(s, 0.17, 0, 0.09, 0.34, 0.09))
    # The square body.
    parts.append(box(0, 0.60, 0, 0.38, 0.56, 0.38))
    # Arms: hanging at the sides (moved in a hair so they touch the body), or reaching for you when infected.
    for s in (-1, 1):
        if infected:
            parts.append(box(s * 0.216, 0.78, -0.35, 0.07, 0.07, 0.46))
        else:
            parts.append(box(s * 0.215, 0.55, 0, 0.07, 0.36, 0.07))
    # Neck and head (the infected's head hangs off to one side).
    hx, hy = (0.07, 1.03) if infected else (0.0, 1.08)
    parts.append(rod(0, 0.84, 0, 0.07, 0.12))
    head = ball(hx, hy, 0, 0.22)
    parts.append(head)
    # The kind ones: a halo on a post (and, while they're still themselves, an antenna with a light).
    if kind:
        top = hy + 0.32
        parts.append(rod(hx, hy + 0.15, 0, 0.022, top - hy - 0.15 + (0.04 if not infected else 0.0)))
        parts.append(ring(hx, top, 0, 0.2, 0.026))
        parts.append(box(hx, top, 0, 0.4, 0.03, 0.03))  # two spokes hold the halo to the post
        parts.append(box(hx, top, 0, 0.03, 0.03, 0.4))
        if not infected:
            parts.append(ball(hx, top + 0.06, 0, 0.045))
    body = Manifold.batch_boolean(parts, OpType.Add)
    # Eyes: front of the head, a little up; bigger when infected. Sockets in the body, inlays that fill them.
    size = 0.055 if infected else 0.045
    eyes = Manifold.batch_boolean(
        [ball(hx + s * 0.22 * 0.38, hy + 0.22 * 0.15, -0.22 * 0.9, size) for s in (-1, 1)],
        OpType.Add)
    inlay = eyes ^ head
    return body - eyes, inlay

def to_mesh(m):
    mesh = m.to_mesh()
    v = np.array(mesh.vert_properties)[:, :3] * MM
    # Game (x, y up, -z front) -> printer (x, y back, z up), standing on z = 0, facing the printer's front (-y).
    v = np.column_stack([-v[:, 0], v[:, 2], v[:, 1] + BASE_H])
    return trimesh.Trimesh(v, np.array(mesh.tri_verts), process=True)

def main():
    out = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(__file__), "stl")
    os.makedirs(out, exist_ok=True)
    for name, rgb, kind, group in CHARACTERS:
        for infected in (False, True):
            version = ("corrupted" if group == "helix" else "infected") if infected else ("uncorrupted" if group == "helix" else "normal")
            body, eyes = figure(kind, infected)
            for part, m in (("body", body), ("eyes", eyes)):
                mesh = to_mesh(m)
                assert mesh.is_watertight, f"{name} {version} {part} is not watertight"
                mesh.export(os.path.join(out, f"{name}-{version}-{part}.stl"))
            b = to_mesh(body)
            print(f"{name:15} {version:11} {b.bounds[1][2]:5.1f} mm tall, {b.volume / 1000:5.1f} cm3")

if __name__ == "__main__":
    main()
