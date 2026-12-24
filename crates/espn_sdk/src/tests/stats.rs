use std::collections::BTreeMap;

use serde::Deserialize;

use crate::generated::paging::DST_LINEUP_SLOT_ID;
use crate::generated::Stat;
use Stat::*;

#[derive(Deserialize)]
struct Fixture {
    #[serde(rename = "scoringItems")]
    scoring_items: Vec<Item>,
    lines: Vec<Line>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Item {
    stat_id: i64,
    points: f64,
    points_overrides: BTreeMap<i64, f64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Line {
    season: u16,
    week: u16,
    position: i64,
    applied_total: f64,
    stats: BTreeMap<i64, f64>,
}

impl Line {
    fn get(&self, stat: Stat) -> f64 {
        self.stats.get(&stat.espn_id()).copied().unwrap_or(0.0)
    }

    fn sum(&self, stats: &[Stat]) -> f64 {
        stats.iter().map(|s| self.get(*s)).sum()
    }

    fn label(&self) -> String {
        format!(
            "position {} in {} week {}",
            self.position, self.season, self.week
        )
    }
}

fn data() -> Fixture {
    serde_json::from_str(&crate::tests::fixture("stat_lines.json")).unwrap()
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.01
}

#[test]
fn scoring_by_name_gives_espn_totals() {
    let offense = [
        (PassYd, 0.04),
        (PassTd, 4.0),
        (Pass2pt, 2.0),
        (PassInt, -2.0),
        (RushYd, 0.1),
        (RushTd, 6.0),
        (Rush2pt, 2.0),
        (RecYd, 0.1),
        (RecTd, 6.0),
        (Rec2pt, 2.0),
        (Receptions, 1.0),
        (FumLost, -2.0),
        (FumRecTd, 6.0),
        (KickRetTd, 6.0),
        (PuntRetTd, 6.0),
        (IntReturnTd, 6.0),
        (FumbleReturnTd, 6.0),
        (DefBlockedTd, 6.0),
        (Total2ptRet, 2.0),
        (Total1ptSafety, 1.0),
        (Fg0_39, 3.0),
        (Fg40_49, 4.0),
        (Fg50_59, 5.0),
        (Fg60p, 6.0),
        (FgMiss, -1.0),
        (Xpm, 1.0),
    ];
    let defense = [
        (DefSack, 1.0),
        (DefInt, 2.0),
        (DefFumRec, 2.0),
        (DefBlock, 2.0),
        (DefSafety, 2.0),
        (DefPts0, 5.0),
        (DefPts1_6, 4.0),
        (DefPts7_13, 3.0),
        (DefPts14_17, 1.0),
        (DefPts28_34, -1.0),
        (DefPts35_45, -3.0),
        (DefPts46p, -5.0),
        (DefYd0_99, 5.0),
        (DefYd100_199, 3.0),
        (DefYd200_299, 2.0),
        (DefYd350_399, -1.0),
        (DefYd400_449, -3.0),
        (DefYd450_499, -5.0),
        (DefYd500_549, -6.0),
        (DefYd550p, -7.0),
    ];
    let data = data();
    let mut named: Vec<(i64, f64, f64)> = Vec::new();
    named.extend(offense.iter().map(|(s, p)| (s.espn_id(), *p, *p)));
    named.extend(defense.iter().map(|(s, p)| (s.espn_id(), 0.0, *p)));
    named.sort_by_key(|row| row.0);
    let mut sent: Vec<(i64, f64, f64)> = data
        .scoring_items
        .iter()
        .map(|i| {
            let dst = i
                .points_overrides
                .get(&DST_LINEUP_SLOT_ID)
                .copied()
                .unwrap_or(i.points);
            (i.stat_id, i.points, dst)
        })
        .collect();
    sent.sort_by_key(|row| row.0);
    assert_eq!(named, sent);

    for line in &data.lines {
        let total: f64 = named
            .iter()
            .map(|(id, points, dst)| {
                let points = if line.position == DST_LINEUP_SLOT_ID {
                    dst
                } else {
                    points
                };
                line.stats.get(id).copied().unwrap_or(0.0) * points
            })
            .sum();
        assert!(close(total, line.applied_total), "{}", line.label());
    }
}

#[test]
fn every_n_counts_whole_groups() {
    let groups: [(Stat, &[(Stat, f64)]); 9] = [
        (
            PassYd,
            &[
                (PassYdEvery5, 5.0),
                (PassYdEvery10, 10.0),
                (PassYdEvery20, 20.0),
                (PassYdEvery25, 25.0),
                (PassYdEvery50, 50.0),
                (PassYdEvery100, 100.0),
            ],
        ),
        (PassCmp, &[(PassCmpEvery5, 5.0), (PassCmpEvery10, 10.0)]),
        (PassInc, &[(PassIncEvery5, 5.0), (PassIncEvery10, 10.0)]),
        (
            RushYd,
            &[
                (RushYdEvery5, 5.0),
                (RushYdEvery10, 10.0),
                (RushYdEvery20, 20.0),
                (RushYdEvery25, 25.0),
                (RushYdEvery50, 50.0),
                (RushYdEvery100, 100.0),
            ],
        ),
        (RushAtt, &[(RushAttEvery5, 5.0), (RushAttEvery10, 10.0)]),
        (
            RecYd,
            &[
                (RecYdEvery5, 5.0),
                (RecYdEvery10, 10.0),
                (RecYdEvery20, 20.0),
                (RecYdEvery25, 25.0),
                (RecYdEvery50, 50.0),
                (RecYdEvery100, 100.0),
            ],
        ),
        (Receptions, &[(RecEvery5, 5.0), (RecEvery10, 10.0)]),
        (
            KickRetYd,
            &[(KickRetYdEvery10, 10.0), (KickRetYdEvery25, 25.0)],
        ),
        (FgYd, &[(FgYdEvery5, 5.0), (FgYdEvery100, 100.0)]),
    ];
    for line in data().lines {
        for (total, parts) in groups {
            let total = line.get(total).max(0.0);
            for (part, size) in parts {
                assert_eq!(
                    line.get(*part),
                    (total / size).floor(),
                    "{part} for {}",
                    line.label()
                );
            }
        }
    }
}

#[test]
fn ranges_match_the_total_they_describe() {
    let points = [
        (DefPts0, 0.0, 0.0),
        (DefPts1_6, 1.0, 6.0),
        (DefPts7_13, 7.0, 13.0),
        (DefPts14_17, 14.0, 17.0),
        (DefPts18_21, 18.0, 21.0),
        (DefPts22_27, 22.0, 27.0),
        (DefPts28_34, 28.0, 34.0),
        (DefPts35_45, 35.0, 45.0),
        (DefPts46p, 46.0, f64::MAX),
    ];
    let yards = [
        (DefYd0_99, f64::MIN, 99.0),
        (DefYd100_199, 100.0, 199.0),
        (DefYd200_299, 200.0, 299.0),
        (DefYd300_349, 300.0, 349.0),
        (DefYd350_399, 350.0, 399.0),
        (DefYd400_449, 400.0, 449.0),
        (DefYd450_499, 450.0, 499.0),
        (DefYd500_549, 500.0, 549.0),
        (DefYd550p, 550.0, f64::MAX),
    ];
    let mut defenses = 0;
    for line in data()
        .lines
        .iter()
        .filter(|l| l.position == DST_LINEUP_SLOT_ID)
    {
        defenses += 1;
        for (total, ranges) in [(DefPtsAllowed, points), (DefYdAllowed, yards)] {
            let total = line.get(total);
            for (range, low, high) in ranges {
                let inside = (low..=high).contains(&total);
                assert_eq!(line.get(range) == 1.0, inside, "{range}, {}", line.label());
            }
        }
    }
    assert!(defenses > 3);
}

#[test]
fn totals_are_the_sum_of_their_parts() {
    let sums: [(Stat, &[Stat]); 14] = [
        (PassAtt, &[PassCmp, PassInc]),
        (Fgm, &[Fg0_39, Fg40_49, Fg50p]),
        (FgAttTotal, &[Fgm, FgMiss]),
        (Fg50p, &[Fg50_59, Fg60p]),
        (FgAtt50p, &[Fg50p, FgMiss50p]),
        (FgAtt40_49, &[Fg40_49, FgMiss40_49]),
        (FgAtt0_39, &[Fg0_39, FgMiss0_39]),
        (FgAttYd, &[FgYd, FgMissYd]),
        (XpAtt, &[Xpm, XpMiss]),
        (DefHalfSack, &[DefSack, DefSack]),
        (DefTd, &[IntReturnTd, FumbleReturnTd]),
        (DefTackle, &[DefTackleAst, DefTackleSolo]),
        (
            TotalRetTd,
            &[
                KickRetTd,
                PuntRetTd,
                IntReturnTd,
                FumbleReturnTd,
                DefBlockedTd,
            ],
        ),
        (Turnovers, &[PassInt, FumLost]),
    ];
    let lines = data().lines;
    for (total, parts) in sums {
        assert!(lines.iter().any(|l| l.get(total) > 0.0), "{total} unseen");
        for line in &lines {
            assert_eq!(
                line.get(total),
                line.sum(parts),
                "{total}, {}",
                line.label()
            );
        }
    }
}

#[test]
fn every_id_maps_back_to_itself() {
    for id in (0..=234).filter(|id| *id != 41) {
        let stat = Stat::from_espn(id);
        assert!(!matches!(stat, Unknown(_)), "{id} has no name");
        assert_eq!(stat.espn_id(), id);
    }
    assert_eq!(Stat::from_espn(41), Receptions);
}

#[test]
fn stat_names_cover_every_id() {
    let names = crate::stat_names();
    assert!(names.keys().copied().eq(0..=234));
    assert_eq!(names[&99], "def_sack");
    assert_eq!((names[&41].as_ref(), names[&53].as_ref()), ("rec", "rec"));
}
