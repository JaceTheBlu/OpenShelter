#!/usr/bin/env python3
"""Tables of docs/BALANCE.md from the CSV files of tools/balance.sh (Markdown on stdout)."""

import statistics
import sys
from pathlib import Path

PROFILES = ("continuous", "sessions")
HORIZONS = (1, 3, 7, 30)
CURVE_HOURS = (1, 6, 12, 24, 48, 72, 168, 336, 504, 720)
CURVE_COLUMNS = (
    ("population", "Population"),
    ("capacity", "Places"),
    ("power", "Énergie"),
    ("water", "Eau"),
    ("food", "Nourriture"),
    ("cells", "Piles"),
    ("medkit", "Trousses"),
    ("rooms", "Salles"),
    ("deaths", "Morts"),
    ("morale", "Moral"),
    ("level", "Niveau moyen"),
)


def read(path):
    """The samples and the totals of one game."""
    lines = path.read_text().splitlines()
    names = lines[0].split(",")
    samples = []
    totals = {}
    for line in lines[1:]:
        if line.startswith("# "):
            kind, name, value = line[2:].split(",")
            if kind != "hash":
                totals[(kind, name)] = int(value)
        else:
            samples.append(dict(zip(names, map(int, line.split(",")))))
    return samples, totals


def spread(values):
    """Median, then the range."""
    median = round(statistics.median(values))
    low, high = min(values), max(values)
    return str(median) if low == high else f"{median} ({low} à {high})"


def table(head, rows):
    print("| " + " | ".join(head) + " |")
    print("|" + "---|" * len(head))
    for row in rows:
        print("| " + " | ".join(row) + " |")
    print()


def main():
    folder = Path(sys.argv[1])
    games = {}
    for profile in PROFILES:
        for days in HORIZONS:
            paths = sorted(folder.glob(f"{profile}_{days}_*.csv"))
            if not paths:
                sys.exit(f"no game {profile} of {days} day(s) in {folder}")
            games[profile, days] = [read(path) for path in paths]
    measures = (
        ("Population à la fin", lambda s, t: s[-1]["population"]),
        ("Piles à la fin", lambda s, t: s[-1]["cells"]),
        ("Salles à la fin", lambda s, t: s[-1]["rooms"]),
        ("Morts en présence, toutes causes", lambda s, t: t.get(("event", "death"), 0)),
        ("dont explorateurs (en présence)", lambda s, t: t.get(("event", "explorer_fell"), 0)),
        ("Morts au total, absences comprises", lambda s, t: s[-1]["deaths"]),
        ("Incidents", lambda s, t: t.get(("event", "incident"), 0)),
        ("Arrivées", lambda s, t: t.get(("event", "arrival"), 0)),
        ("Constructions", lambda s, t: t.get(("event", "build"), 0)),
        ("Améliorations", lambda s, t: t.get(("event", "upgrade"), 0)),
        ("Quêtes réussies", lambda s, t: t.get(("event", "quest_done"), 0)),
        ("Objectifs encaissés", lambda s, t: t.get(("event", "objective"), 0)),
        ("Production perdue, stock plein (fois)", lambda s, t: t.get(("event", "storage_full"), 0)),
        ("Temps sans nourriture (%)", lambda s, t: t.get(("empty", "base:food"), 0)),
        ("Temps sans eau (%)", lambda s, t: t.get(("empty", "base:water"), 0)),
        ("Temps sans énergie (%)", lambda s, t: t.get(("empty", "base:power"), 0)),
        ("Construction voulue impayable (%)", lambda s, t: t.get(("blocked", "cells"), 0)),
        ("Construction voulue sans place (%)", lambda s, t: t.get(("blocked", "space"), 0)),
        ("Plus long temps sans nouveauté (min)", lambda s, t: t.get(("quiet", "longest_minutes"), 0)),
        ("Temps mort, présence (%)", lambda s, t: t.get(("quiet", "percent"), 0)),
    )
    for profile in PROFILES:
        print(f"### Profil `{profile}` : fin de partie\n")
        rows = [
            [label] + [spread([of(*game) for game in games[profile, days]]) for days in HORIZONS]
            for label, of in measures
        ]
        table(["Mesure"] + [f"{days} j" for days in HORIZONS], rows)
    for profile in PROFILES:
        print(f"### Profil `{profile}` : courbes sur 30 jours (médiane des graines)\n")
        rows = []
        for hour in CURVE_HOURS:
            # The last sample at or before the hour (an absence jumps over hours).
            points = [
                [sample for sample in samples if sample["hour"] <= hour][-1]
                for samples, _ in games[profile, 30]
            ]
            rows.append(
                [str(hour)]
                + [str(round(statistics.median(p[key] for p in points))) for key, _ in CURVE_COLUMNS]
            )
        table(["Heure"] + [label for _, label in CURVE_COLUMNS], rows)


if __name__ == "__main__":
    main()
