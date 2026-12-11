"""Type hints for Hollow Hours mod scripts (script.py). Put this file next to your script (hh-sdk new does) and your
editor (PyCharm / IntelliJ IDEA, VS Code, Visual Studio) autocompletes the game's functions.

A script defines any of these, and returns a list of actions:

    def on_start(game): ...
    def on_tick(game): ...          # every 2 seconds in Infection
    def on_night(game, n): ...
    def on_over(game, why): ...

Scripts run sandboxed: no files, no network, no other programs; only math, random, re, itertools, functools,
collections, string, statistics and json can be imported.
"""
from typing import Literal, TypedDict

class Game(TypedDict, total=False):
    place: str           # the map you're on, like "The cozy house"
    infection: float     # 0..1
    food: float          # 0..1
    water: float         # 0..1
    fear: float          # 0..1
    survived: float      # seconds
    credits: int         # H$
    night: int | None    # story night (1-5), None outside story mode
    hidden: bool
    near: list[str]      # characters within 8 tiles
    infected: int        # how many are infected
    time: str            # "23:41"

class Action(TypedDict, total=False): ...

def say(who: str, text: str) -> Action: """A character says something (a bubble over them)."""
def log(text: str) -> Action: """A line in the game's log."""
def give(food: float = 0, water: float = 0) -> Action: """Add food or water (0..1)."""
def credits(n: int) -> Action: """Give H$ credits."""
def fear(x: float) -> Action: """Add fear (0..1)."""
def item(kind: Literal["food", "water"]) -> Action: """Drop a supply near you."""
