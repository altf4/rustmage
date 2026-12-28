use super::*;
use DraftAction::*;
use rustmage::draft::{Draft, DraftAction, DraftLook};

fn advance_pick(d: &mut Draft, p: usize, a: DraftAction) {
    let mut fork = d.clone();
    let idx = d.actions(p).iter().position(|x| x == &a).unwrap();
    assert!(d.apply(p, a));
    assert!(fork.apply_index(p, idx));
    for player in 0..2 {
        assert_eq!(d.view(player), fork.view(player));
    }
}
const fn fixture(ability: DraftAbility) -> CardRules {
    CardRules {
        effect: Effect::Creature(1, 1),
        extras: match ability {
            DraftAbility::WatchNextPlayerPick => &CardExtras {
                draft: Some(DraftAbility::WatchNextPlayerPick),
                ..CardExtras::EMPTY
            },
            DraftAbility::InspectPack => &CardExtras {
                draft: Some(DraftAbility::InspectPack),
                ..CardExtras::EMPTY
            },
            DraftAbility::RevealAndWatchPack => &CardExtras {
                draft: Some(DraftAbility::RevealAndWatchPack),
                ..CardExtras::EMPTY
            },
            _ => &CardExtras::EMPTY,
        },
        ..CardRules::EMPTY
    }
}

#[test]
fn draft_forks_keep_private_looks_and_next_picks_with_their_observers() {
    let [spy, watch, inspect, hidden, other] = [
        "Hill Giant",
        "Goblin Piker",
        "Grizzly Bears",
        "Forest",
        "Swamp",
    ]
    .map(|n| Card::from_name(n).unwrap());
    const SPY: CardRules = fixture(DraftAbility::RevealAndWatchPack);
    const WATCH: CardRules = fixture(DraftAbility::WatchNextPlayerPick);
    const INSPECT: CardRules = fixture(DraftAbility::InspectPack);
    let _rules = fixture_rules::activate(&[(spy, &SPY), (watch, &WATCH), (inspect, &INSPECT)]);
    let mut d = Draft::new(vec![
        vec![vec![spy, hidden, inspect], vec![watch, other, hidden]],
        vec![vec![other], vec![hidden]],
    ])
    .unwrap();
    for p in 0..2 {
        advance_pick(&mut d, p, Open);
        advance_pick(&mut d, p, Pick(0));
    }
    advance_pick(
        &mut d,
        1,
        WatchPlayer {
            source: 0,
            player: 0,
        },
    );
    for p in 0..2 {
        advance_pick(&mut d, p, Pass);
    }
    for p in 0..2 {
        advance_pick(&mut d, p, Open);
    }
    advance_pick(&mut d, 0, Pick(0));
    assert_eq!(
        d.view(1).unwrap().looks,
        [DraftLook::PlayerPick {
            player: 0,
            card: other
        }]
    );
    assert!(d.view(0).unwrap().looks.is_empty());
    advance_pick(&mut d, 1, Pick(0));
    let mut declined = d.clone();
    advance_pick(&mut declined, 0, Look(false));
    assert!(declined.view(0).unwrap().looks.is_empty());
    advance_pick(&mut d, 0, Look(true));
    assert_eq!(
        d.view(0).unwrap().looks,
        [DraftLook::PackPick {
            pack: 0,
            card: hidden
        }]
    );
    for p in 0..2 {
        advance_pick(&mut d, p, Pass);
    }
    for p in 0..2 {
        advance_pick(&mut d, p, Open);
    }
    advance_pick(&mut d, 0, Pick(0));
    let old = d.view(0);
    assert!(!d.apply(0, Inspect { source: 2, pack: 1 }));
    assert_eq!(d.view(0), old);
    advance_pick(&mut d, 0, Inspect { source: 2, pack: 3 });
    assert_eq!(
        d.view(0).unwrap().looks.last(),
        Some(&DraftLook::Pack {
            pack: 3,
            cards: vec![hidden]
        })
    );
    assert_eq!(d.view(1).unwrap().looks.len(), 1);
    assert!(!d.apply(0, Inspect { source: 2, pack: 2 }));
}
