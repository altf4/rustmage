use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn until(g: &mut Game, action: Action) {
    for _ in 0..15 {
        if g.legal_actions().contains(&action) {
            act(g, action);
            return;
        }
        choose(g, |a| matches!(a, Action::Pass | Action::PutTrigger { .. }));
    }
    panic!("expected {action:?}, got {:?}", g.state.pending);
}
fn searches(g: &mut Game, cards: &[CardId]) {
    for &card in cards {
        until(g, Action::ChooseSearch { card });
    }
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(g, Action::FinishSearch);
    }
    settle(g);
}
fn clause(g: &mut Game, p: Player, wanted: CastCostClause) {
    let index = g
        .observe(p)
        .cast_costs
        .unwrap()
        .clauses
        .iter()
        .position(|e| e.clause == wanted && !e.paid)
        .unwrap() as u16;
    act(g, Action::ChooseCastCost { clause: index });
}

#[test]
fn harmonious_emergence_keeps_the_land_type_and_sacrifices_itself_to_prevent_destruction() {
    let p = Player::P1;
    let mut g = scenario(p);
    let land = put(&mut g, p, "Forest", Zone::Battlefield);
    let foe = put(&mut g, p.other(), "Forest", Zone::Battlefield);
    let aura = put(&mut g, p, "Harmonious Emergence", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: aura });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(foe),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    pay(&mut g);
    settle(&mut g);
    let host = g.object_view(land);
    assert_eq!(host.kinds & 3, 3);
    assert_eq!(host.colors, 16);
    assert!(host.has_subtype("Forest") && host.has_subtype("Spirit"));
    assert_eq!(stats(&g, land), (4, 5));
    assert!(
        g.keywords(land)
            .contains(Keywords::HASTE.union(Keywords::VIGILANCE))
    );
    let murder = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, murder, Some(Target::Card(land)));
    settle(&mut g);
    assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
    assert_eq!(g.object_view(land).zone, Zone::Battlefield);
    assert!(!g.is_creature(land));
    assert!(g.keywords(land).contains(Keywords::INDESTRUCTIBLE));
    g.finish_cleanup();
    assert!(!g.keywords(land).contains(Keywords::INDESTRUCTIBLE));
}

#[test]
fn kura_searches_mixed_land_cards_or_freezes_the_spirits_size_on_creation() {
    let p = Player::P0;
    let mut root = scenario(p);
    let kura = put(&mut root, p, "Kura, the Boundless Sky", Zone::Battlefield);
    let land = put(&mut root, p, "Forest", Zone::Battlefield);
    put(&mut root, p, "Island", Zone::Battlefield);
    put(&mut root, p.other(), "Forest", Zone::Battlefield);
    let a = put(&mut root, p, "Evolving Wilds", Zone::Library);
    let b = put(&mut root, p, "Forest", Zone::Library);
    let c = put(&mut root, p, "Mountain", Zone::Library);
    let removal = put(&mut root, p, "Murder", Zone::Hand);
    cast(&mut root, removal, Some(Target::Card(kura)));
    for mode in [0, 1] {
        let mut g = root.clone();
        until(&mut g, Action::ChooseMode { mode });
        if mode == 0 {
            searches(&mut g, &[a, b, c]);
            for id in [a, b, c] {
                assert_eq!(g.object_view(id).zone, Zone::Hand);
            }
        } else {
            settle(&mut g);
            let token = g
                .state
                .objects
                .iter()
                .position(|o| o.zone == Zone::Battlefield && o.card == Card(7502))
                .unwrap() as CardId;
            assert_eq!(stats(&g, token), (2, 2));
            g.move_object(land, Zone::Graveyard);
            assert_eq!(stats(&g, token), (2, 2));
        }
    }
}

#[test]
fn march_pitches_only_green_cards_and_searches_for_its_strictly_smaller_targets_name() {
    let p = Player::P1;
    let mut g = scenario(p);
    let target = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let expensive = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let found = put(&mut g, p, "Bear Cub", Zone::Library);
    let wrong = put(&mut g, p, "Grizzly Bears", Zone::Library);
    let spell = put(&mut g, p, "March of Burgeoning Life", Zone::Hand);
    let first = put(&mut g, p, "Fang of Shigeki", Zone::Hand);
    let second = put(&mut g, p, "Tamiyo's Safekeeping", Zone::Hand);
    let nongreen = put(&mut g, p, "Shock", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 1, 0];
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, Action::ChooseX { value: 2 });
    act(&mut g, Action::ChooseX { value: 3 });
    act(&mut g, Action::ChooseX { value: 2 });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(expensive),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    act(&mut g, Action::BeginOrderedCosts);
    clause(&mut g, p, CastCostClause::Additional);
    let bad = Action::ChooseAdditionalCost {
        object: g.object_ref(nongreen),
    };
    reject(&mut g, bad);
    for id in [first, second] {
        let object = g.object_ref(id);
        act(&mut g, Action::ChooseAdditionalCost { object });
    }
    clause(&mut g, p, CastCostClause::Mana);
    pay(&mut g);
    assert_eq!(g.state.stack.last().unwrap().x, Some(3));
    for id in [first, second] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    reject(&mut g, Action::ChooseSearch { card: wrong });
    searches(&mut g, &[found]);
    assert_eq!(g.object_view(found).zone, Zone::Battlefield);
    assert!(g.object_view(found).tapped);
}
