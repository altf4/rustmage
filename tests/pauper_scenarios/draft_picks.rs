use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

use DraftAction::*;
use rustmage::draft::{Draft, DraftAction, DraftLook};

fn pick(d: &mut Draft, p: usize, a: DraftAction) {
    let mut replay = d.clone();
    let i = d
        .actions(p)
        .iter()
        .position(|&candidate| candidate == a)
        .unwrap_or_else(|| panic!("missing {a:?}, offered {:?}", d.actions(p)));
    assert!(d.apply(p, a));
    assert!(replay.apply_index(p, i));
    for v in 0..2 {
        assert_eq!(d.view(v), replay.view(v));
    }
}

fn play(name: &str, pt: (i128, i128), flying: bool) {
    let mut g = scenario(P);
    let c = put(&mut g, P, name, Zone::Hand);
    cast(&mut g, c, None);
    settle(&mut g);
    assert_eq!(stats(&g, c), pt);
    assert_eq!(g.keywords(c).contains(Keywords::FLYING), flying);
}

#[test]
fn face_up_extra_picks_return_the_card_or_skip_the_next_pack() {
    for (n, pt, returns) in [
        ("Cogwork Librarian", (3, 3), true),
        ("Leovold's Operative", (3, 2), false),
    ] {
        play(n, pt, false);
        let source = named(n);
        let mut d = Draft::new(vec![vec![
            vec![source, Card::Forest, Card::Swamp],
            vec![Card::Island, Card::Mountain, Card::Plains],
        ]])
        .unwrap();
        let extra = Additional { source: 0, pick: 0 };
        for player in 0..2 {
            pick(&mut d, player, Open);
            pick(&mut d, player, Pick(0));
            assert!(!d.apply(player, extra));
            pick(&mut d, player, Pass);
        }
        assert_eq!(d.view(1).unwrap().face_up, [(0, 0, source)]);
        pick(&mut d, 0, Open);
        pick(&mut d, 0, Pick(0));
        pick(&mut d, 0, extra);
        assert!(d.view(1).unwrap().face_up.is_empty());
        assert!(!d.apply(0, extra));
        assert_eq!(d.view(0).unwrap().pool.contains(&source), !returns);
        pick(&mut d, 0, Pass);
        pick(&mut d, 1, Open);
        pick(&mut d, 1, Pick(0));
        pick(&mut d, 1, Pass);
        pick(&mut d, 0, Open);
        assert_eq!(d.view(0).unwrap().opened, Some((0, vec![Card::Swamp])));
        if returns {
            pick(&mut d, 0, Pick(0));
            pick(&mut d, 0, Pass);
            pick(&mut d, 1, Open);
            assert_eq!(d.view(1).unwrap().opened, Some((1, vec![source])));
        } else {
            assert!(!d.apply(0, Pick(0)));
            pick(&mut d, 0, Pass);
            pick(&mut d, 1, Open);
            assert_eq!(d.view(1).unwrap().opened, Some((0, vec![Card::Swamp])));
        }
        pick(&mut d, 1, Pick(0));
        pick(&mut d, 1, Pass);
        assert!(d.finished());
        assert_eq!(d.view(1).unwrap().pool.contains(&source), returns);
        assert_eq!(
            d.view(0).unwrap().pool.len() + d.view(1).unwrap().pool.len(),
            6
        );
    }
}

#[test]
fn private_looks_track_packs_and_players_independently() {
    let spy = named("Cogwork Spy");
    let sneak = named("Whispergear Sneak");
    let informant = named("Illusionary Informant");
    play("Cogwork Spy", (2, 1), true);
    play("Illusionary Informant", (1, 3), true);
    play("Whispergear Sneak", (1, 1), false);
    let mut d = Draft::new(vec![
        vec![vec![spy, Card::Island], vec![informant, sneak]],
        vec![vec![Card::Forest], vec![Card::Swamp]],
    ])
    .unwrap();
    for player in 0..2 {
        pick(&mut d, player, Open);
        pick(&mut d, player, Pick(0));
        pick(&mut d, player, Pass);
    }
    assert_eq!(d.view(0).unwrap().revealed, [(0, spy), (1, informant)]);
    assert_eq!(d.view(0).unwrap().face_up, [(1, 0, informant)]);
    pick(
        &mut d,
        1,
        WatchPlayer {
            source: 0,
            player: 0,
        },
    );
    pick(&mut d, 1, Open);
    pick(&mut d, 1, Pick(0));
    assert_eq!(d.actions(0), [Look(false), Look(true)]);
    let mut decline = d.clone();
    pick(&mut decline, 0, Look(false));
    assert!(decline.view(0).unwrap().looks.is_empty());
    pick(&mut d, 0, Look(true));
    pick(&mut d, 0, Open);
    pick(&mut d, 0, Pick(0));
    pick(&mut d, 0, Inspect { source: 1, pack: 3 });
    assert_eq!(
        d.view(0).unwrap().looks,
        [
            DraftLook::PackPick {
                pack: 0,
                card: Card::Island
            },
            DraftLook::Pack {
                pack: 3,
                cards: vec![Card::Swamp]
            }
        ]
    );
    assert_eq!(
        d.view(1).unwrap().looks,
        [DraftLook::PlayerPick {
            player: 0,
            card: sneak
        }]
    );
    assert!(!d.apply(0, Inspect { source: 1, pack: 2 }));
}
