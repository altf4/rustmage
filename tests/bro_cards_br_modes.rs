use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn modal(g: &mut Game, card: CardId, mode: u16, x: Option<u32>, targets: &[Target]) {
    act(g, Action::AnnounceCast { card });
    act(g, Action::ChooseMode { mode });
    if let Some(value) = x {
        act(g, Action::ChooseX { value });
    }
    for &target in targets {
        act(g, Action::ChooseTarget { target });
    }
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
    pay(g);
}
#[test]
fn gruesome_realization_and_onslaught_choose_between_resources_and_a_one_sided_combat_effect() {
    let p = Player::P0;
    for name in ["Gruesome Realization", "Mishra's Onslaught"] {
        for mode in [0, 1] {
            let mut g = scenario(p);
            let me = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
            let them = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
            let spell = put(&mut g, p, name, Zone::Hand);
            let n = g.state.objects.len() as CardId;
            modal(&mut g, spell, mode, None, &[]);
            settle(&mut g);
            match (name, mode) {
                ("Gruesome Realization", 0) => {
                    assert_eq!(g.hand_count(p), 2);
                    assert_eq!(g.state.players[p.index()].life, 18);
                }
                ("Gruesome Realization", 1) => {
                    assert_eq!(stats(&g, them), (1, 1));
                    assert_eq!(stats(&g, me), (2, 2));
                }
                (_, 0) => {
                    assert_eq!(g.state.objects.len() as CardId, n + 2);
                    for id in n..n + 2 {
                        assert_eq!(stats(&g, id), (1, 1));
                        let v = g.object_view(id);
                        assert_eq!(v.colors, 0);
                        assert!(v.kinds & 16 != 0 && v.has_subtype("Soldier") && !v.tapped);
                    }
                }
                (_, _) => {
                    assert_eq!(stats(&g, me), (4, 2));
                    assert_eq!(stats(&g, them), (2, 2));
                }
            }
            g.finish_cleanup();
            assert_eq!(stats(&g, me), (2, 2));
            assert_eq!(stats(&g, them), (2, 2));
        }
    }
}
#[test]
fn brotherhoods_end_hits_both_sides_and_planeswalkers_or_only_cheap_artifacts() {
    let p = Player::P1;
    for mode in [0, 1] {
        let mut g = scenario(p);
        let walker = put(&mut g, p, "Chandra, Spark Hunter", Zone::Battlefield);
        g.set_counters(walker, Counters::of(CounterKind::Loyalty, 5));
        let bear = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
        let small = put(&mut g, p.other(), "Short Bow", Zone::Battlefield);
        let large = put(&mut g, p, "Gilded Lotus", Zone::Battlefield);
        let spell = put(&mut g, p, "Brotherhood's End", Zone::Hand);
        modal(&mut g, spell, mode, None, &[]);
        settle(&mut g);
        assert_eq!(g.object_view(large).zone, Zone::Battlefield);
        assert_eq!(
            g.object_view(small).zone,
            if mode == 1 {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
        assert_eq!(
            g.object_view(bear).zone,
            if mode == 0 {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
        assert_eq!(
            g.object_view(walker).counters.loyalty,
            if mode == 0 { 2 } else { 5 }
        );
        assert_eq!(g.state.players[p.index()].life, 20);
    }
}
#[test]
fn gix_command_selects_two_modes_then_chooses_nontarget_recipients_at_resolution() {
    let p = Player::P0;
    let mut g = scenario(p);
    let saved = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let lost = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut g, p, "Gix's Command", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    assert_eq!(
        g.legal_actions()
            .iter()
            .filter(|a| matches!(a, Action::ChooseMode { .. }))
            .count(),
        6
    );
    act(&mut g, Action::ChooseMode { mode: 0 });
    pay(&mut g);
    assert!(g.state.stack.last().unwrap().targets.is_empty());
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let mut decline = g.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(decline.object_view(saved).zone, Zone::Graveyard);
    let choose_saved = Action::ChooseEffectObject {
        object: g.object_ref(saved),
    };
    act(&mut g, choose_saved);
    settle(&mut g);
    assert_eq!(stats(&g, saved), (4, 4));
    assert!(g.keywords(saved).contains(Keywords::LIFELINK));
    assert_eq!(g.object_view(lost).zone, Zone::Graveyard);
    let second = put(&mut g, p, "Gix's Command", Zone::Hand);
    let grave = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    let weaker = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    modal(&mut g, second, 5, None, &[]);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    for id in [lost, grave] {
        let a = Action::SelectGraveyardReturn {
            object: g.object_ref(id),
        };
        act(&mut g, a);
    }
    if g.legal_actions().contains(&Action::FinishGraveyardReturn) {
        act(&mut g, Action::FinishGraveyardReturn);
    }
    let wrong = Action::Sacrifice {
        object: g.object_ref(weaker),
    };
    reject(&mut g, wrong);
    let greatest = Action::Sacrifice {
        object: g.object_ref(saved),
    };
    if g.legal_actions().contains(&greatest) {
        act(&mut g, greatest);
    }
    settle(&mut g);
    assert_eq!(g.object_view(saved).zone, Zone::Graveyard);
    assert_eq!(g.object_view(weaker).zone, Zone::Battlefield);
    assert_eq!(g.object_view(lost).zone, Zone::Hand);
    assert_eq!(g.object_view(grave).zone, Zone::Hand);
}
#[test]
fn mishras_command_uses_one_x_and_distinct_target_groups_for_each_pair() {
    let p = Player::P1;
    let foe = p.other();
    for mode in 0..6 {
        let mut g = scenario(p);
        let creature = put(&mut g, foe, "Hill Giant", Zone::Battlefield);
        let walker = put(&mut g, foe, "Chandra, Spark Hunter", Zone::Battlefield);
        g.set_counters(walker, Counters::of(CounterKind::Loyalty, 5));
        let boost = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let discarded = put(&mut g, foe, "Forest", Zone::Hand);
        let spell = put(&mut g, p, "Mishra's Command", Zone::Hand);
        let players = Target::Player(foe);
        let hit = Target::Card(creature);
        let loyalty = Target::Card(walker);
        let pump = Target::Card(boost);
        let targets = match mode {
            0 => [players, hit],
            1 => [players, loyalty],
            2 => [players, pump],
            3 => [hit, loyalty],
            4 => [hit, pump],
            _ => [loyalty, pump],
        };
        modal(&mut g, spell, mode, Some(2), &targets);
        if mode < 3 {
            act(&mut g, Action::Pass);
            act(&mut g, Action::Pass);
            assert_eq!(g.actor(), Some(foe));
            assert!(!g.observe(p).objects.iter().any(|o| o.id == discarded));
            act(&mut g, Action::Discard { card: discarded });
            if g.legal_actions().contains(&Action::DeclineEffectPayment) {
                act(&mut g, Action::DeclineEffectPayment);
            }
        }
        settle(&mut g);
        assert_eq!(
            g.state.players[foe.index()].cards_drawn_this_turn,
            if mode < 3 { 1 } else { 0 }
        );
        assert_eq!(
            g.object_view(creature).damage,
            if targets.contains(&hit) { 2 } else { 0 }
        );
        assert_eq!(
            g.object_view(walker).counters.loyalty,
            if targets.contains(&loyalty) { 3 } else { 5 }
        );
        assert_eq!(
            stats(&g, boost),
            if targets.contains(&pump) {
                (4, 2)
            } else {
                (2, 2)
            }
        );
        assert_eq!(
            g.keywords(boost).contains(Keywords::HASTE),
            targets.contains(&pump)
        );
    }
}
#[test]
fn kroog_checks_land_control_at_announcement_and_resolution_and_damages_the_chosen_side() {
    let p = Player::P0;
    let mut g = scenario(p);
    let land = put(&mut g, p.other(), "Mountain", Zone::Battlefield);
    let own = put(&mut g, p, "Forest", Zone::Battlefield);
    let theirs = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let mine = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut g, p, "The Fall of Kroog", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(own),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    pay(&mut g);
    let mut protected = g.clone();
    put(
        &mut protected,
        p.other(),
        "Metropolis Reformer",
        Zone::Battlefield,
    );
    settle(&mut protected);
    assert_eq!(protected.object_view(land).zone, Zone::Graveyard);
    assert_eq!(protected.object_view(theirs).damage, 0);
    assert_eq!(protected.state.players[p.other().index()].life, 20);
    let mut changed = g.clone();
    changed.record_control(changed.object_ref(land), p, None);
    settle(&mut g);
    settle(&mut changed);
    assert_eq!(g.object_view(land).zone, Zone::Graveyard);
    assert_eq!(changed.object_view(land).zone, Zone::Battlefield);
    for b in [&g, &changed] {
        assert_eq!(b.object_view(theirs).damage, 1);
        assert_eq!(b.object_view(mine).damage, 0);
        assert_eq!(b.state.players[p.other().index()].life, 17);
    }
}
#[test]
fn melded_mishra_chooses_three_on_entry_and_again_on_attack() {
    let p = Player::P1;
    let mut g = scenario(p);
    let id = put(&mut g, p, "Mishra, Lost to Phyrexia", Zone::Exile);
    assert!(g.object_view(id).card.is_meld_face());
    let enemy = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let bow = put(&mut g, p.other(), "Short Bow", Zone::Battlefield);
    let hand = ["Plains", "Swamp"].map(|name| put(&mut g, p.other(), name, Zone::Hand));
    let movement = g.entry_move(id, Zone::Battlefield, false);
    g.stage_entries(vec![movement], None);
    g.prepare_triggers();
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    assert_eq!(
        g.legal_actions()
            .iter()
            .filter(|a| matches!(a, Action::ChooseMode { .. }))
            .count(),
        20
    );
    act(&mut g, Action::ChooseMode { mode: 0 });
    for target in [
        Target::Player(p.other()),
        Target::Player(p.other()),
        Target::Card(bow),
    ] {
        act(&mut g, Action::ChooseTarget { target });
    }
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    for card in hand {
        if g.legal_actions().contains(&Action::Discard { card }) {
            act(&mut g, Action::Discard { card });
        }
    }
    settle(&mut g);
    assert_eq!(g.hand_count(p.other()), 0);
    assert_eq!(g.state.players[p.other().index()].life, 17);
    assert_eq!(g.object_view(bow).zone, Zone::Graveyard);
    assert_eq!(stats(&g, id), (9, 9));
    g.state.objects[id as usize].summoning_sick = false;
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: id });
    act(&mut g, Action::FinishAttackers);
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    act(&mut g, Action::ChooseMode { mode: 19 });
    let start = g.state.objects.len() as CardId;
    settle(&mut g);
    assert!(
        g.keywords(id)
            .contains(Keywords::MENACE.union(Keywords::TRAMPLE))
    );
    assert_eq!(stats(&g, enemy), (2, 2));
    assert_eq!(g.state.objects.len() as CardId, start + 2);
    for i in start..start + 2 {
        assert!(g.object_view(i).tapped && g.object_view(i).has_subtype("Powerstone"));
    }
}
