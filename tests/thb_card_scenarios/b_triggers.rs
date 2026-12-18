//! Cards observing completed casts, acquired targets, hand size and individual draws.
use crate::support::*;
use crate::thb::{aim, branch};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};
fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn order(g: &mut Game) {
    while let Some(action) = g
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::PutTrigger { .. }))
    {
        branch(g, action);
    }
}

#[test]
fn enemy_penalty_tracks_only_opposing_hands_and_each_discards_on_its_controllers_upkeep() {
    let p = Player::P1;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Enemy of Enlightenment", Zone::Hand);
    let own = put(&mut g, p, "Forest", Zone::Hand);
    let foreign = put(&mut g, p.other(), "Mountain", Zone::Hand);
    for owner in [p, p.other()] {
        put(&mut g, owner, "Island", Zone::Hand);
    }
    assert_eq!(stats(&g, source), (5, 5));
    let mut lethal = g.clone();
    for _ in 0..3 {
        put(&mut lethal, p.other(), "Forest", Zone::Hand);
    }
    cast(&mut lethal, source, None);
    settle(&mut lethal);
    assert_eq!(lethal.object_view(source).zone, Zone::Graveyard);
    assert_eq!(stats(&lethal, source), (5, 5));
    cast(&mut g, source, None);
    settle(&mut g);
    assert_eq!(stats(&g, source), (3, 3));
    assert!(g.keywords(source).contains(Keywords::FLYING));
    let mut their_turn = g.clone();
    their_turn.state.active = p.other();
    their_turn.begin_step(Step::Upkeep);
    their_turn.prepare_triggers();
    assert!(their_turn.state.stack.is_empty());
    g.begin_step(Step::Upkeep);
    g.prepare_triggers();
    passes(&mut g);
    assert_eq!(g.actor(), Some(p));
    reject(&mut g, Action::Discard { card: foreign });
    branch(&mut g, Action::Discard { card: own });
    assert_eq!(g.actor(), Some(p.other()));
    branch(&mut g, Action::Discard { card: foreign });
    settle(&mut g);
    assert_eq!(
        [own, foreign].map(|id| g.object_view(id).zone),
        [Zone::Graveyard; 2]
    );
    assert_eq!(stats(&g, source), (4, 4));
}

#[test]
fn blessing_draws_three_then_charges_each_cast_and_sacrifices_before_targeting_effects() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Treacherous Blessing", Zone::Hand);
    cast(&mut g, source, None);
    settle(&mut g);
    assert_eq!(g.hand_count(p), 3);
    assert_eq!(g.state.players[p.index()].life, 20);
    for life in [19, 18] {
        let body = put(&mut g, p, "Bear Cub", Zone::Hand);
        cast(&mut g, body, None);
        passes(&mut g);
        assert_eq!(g.state.players[p.index()].life, life);
        assert!(!g.on_battlefield(body));
        settle(&mut g);
    }
    assert_eq!(g.state.players[p.index()].damage_received_this_turn, 0);
    let mut ability = g.clone();
    let mite = put(&mut ability, p, "Haywire Mite", Zone::Battlefield);
    branch(
        &mut ability,
        Action::AnnounceActivate {
            card: mite,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    aim(&mut ability, Target::Card(source));
    pay(&mut ability);
    order(&mut ability);
    settle(&mut ability);
    assert_eq!(ability.object_view(source).zone, Zone::Graveyard);
    assert_eq!(ability.state.players[p.index()].life, 20);
    let spell = put(&mut g, p.other(), "Disenchant", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, spell, Some(Target::Card(source)));
    passes(&mut g);
    assert_eq!(g.object_view(source).zone, Zone::Graveyard);
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 18);
}

#[test]
fn dreams_deals_a_separate_point_for_each_opposing_draw_even_after_it_leaves() {
    let p = Player::P0;
    for owner in [p, p.other()] {
        let mut g = scenario(p);
        let dreams = put(&mut g, owner, "Underworld Dreams", Zone::Battlefield);
        let blessing = put(&mut g, p, "Treacherous Blessing", Zone::Hand);
        cast(&mut g, blessing, None);
        passes(&mut g);
        passes(&mut g);
        order(&mut g);
        assert_eq!(g.hand_count(p), 3);
        let count = if owner == p { 0 } else { 3 };
        assert_eq!(g.state.stack.len(), count);
        g.move_object(dreams, Zone::Graveyard);
        for index in 0..count {
            passes(&mut g);
            assert_eq!(g.state.players[p.index()].life, 19 - index as i128);
        }
        assert_eq!(
            g.state.players[p.index()].damage_received_this_turn,
            count as u128
        );
    }
}

#[test]
fn trickster_and_manticore_observe_only_the_first_friendly_cast_on_an_opposing_turn() {
    let p = Player::P0;
    for (name, aimed) in [("Arena Trickster", false), ("Dreamstalker Manticore", true)] {
        for (active, late) in [(p, false), (p.other(), false), (p.other(), true)] {
            let mut g = scenario(active);
            let watcher = put(
                &mut g,
                p,
                name,
                if late { Zone::Hand } else { Zone::Battlefield },
            );
            let target = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
            if active != p {
                let opposing = put(&mut g, active, "Bear Cub", Zone::Hand);
                cast(&mut g, opposing, None);
                assert_eq!(g.state.stack.len(), 1);
                settle(&mut g);
            }
            for index in 0..2 {
                if index == 1 && late {
                    g.move_object(watcher, Zone::Battlefield);
                }
                let shock = put(&mut g, p, "Shock", Zone::Hand);
                if g.actor() != Some(p) {
                    act(&mut g, Action::Pass);
                }
                cast(&mut g, shock, Some(Target::Player(p.other())));
                let fires = index == 0 && active != p && !late;
                if fires && aimed {
                    let mut player = g.clone();
                    aim(&mut player, Target::Player(p.other()));
                    passes(&mut player);
                    assert_eq!(player.state.players[p.other().index()].life, 19);
                    aim(&mut g, Target::Card(target));
                }
                assert_eq!(g.state.stack.len(), 1 + usize::from(fires));
                settle(&mut g);
            }
            let saw_first = active != p && !late;
            assert_eq!(
                g.object_view(target).damage,
                if aimed && saw_first { 1 } else { 0 }
            );
            assert_eq!(
                g.counter_count(watcher, CounterKind::PlusOne),
                if !aimed && saw_first { 1 } else { 0 }
            );
            assert_eq!(g.state.players[p.other().index()].life, 16);
        }
    }
}

#[test]
fn heroes_pump_the_friendly_team_at_resolution_even_if_their_target_disappears() {
    let p = Player::P1;
    for (name, power, toughness, satyr) in [
        ("Hero of the Games", 3, 2, false),
        ("Heroes of the Revel", 4, 4, true),
    ] {
        let mut g = scenario(p);
        let source = put(&mut g, p, name, Zone::Hand);
        let ally = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let foreign = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        cast(&mut g, source, None);
        settle(&mut g);
        assert_eq!(g.controlled_token_ids(p).count(), usize::from(satyr));
        let token = g.controlled_token_ids(p).next();
        if let Some(id) = token {
            let v = g.object_view(id);
            assert!(v.has_subtype("Satyr") && !v.tapped);
            assert_eq!((v.colors, v.power, v.toughness), (8, 1, 1));
            assert!(g.keywords(id).contains(Keywords::CANT_BLOCK));
        }
        for (caster, target) in [(p, ally), (p.other(), source)] {
            let mut unrelated = g.clone();
            let card = put(&mut unrelated, caster, "Giant Growth", Zone::Hand);
            if caster != p {
                act(&mut unrelated, Action::Pass);
            }
            cast(&mut unrelated, card, Some(Target::Card(target)));
            assert_eq!(unrelated.state.stack.len(), 1);
        }
        let boost = put(&mut g, p, "Giant Growth", Zone::Hand);
        cast(&mut g, boost, Some(Target::Card(source)));
        assert_eq!(g.state.stack.len(), 2);
        let mut gone = g.clone();
        let murder = put(&mut gone, p.other(), "Murder", Zone::Hand);
        act(&mut gone, Action::Pass);
        cast(&mut gone, murder, Some(Target::Card(source)));
        settle(&mut gone);
        assert_eq!(gone.object_view(source).zone, Zone::Graveyard);
        assert_eq!(stats(&gone, ally), (3, 2));
        passes(&mut g);
        assert_eq!(stats(&g, source), (power + 1, toughness));
        assert_eq!(stats(&g, ally), (3, 2));
        assert_eq!(stats(&g, foreign), (3, 3));
        if let Some(id) = token {
            assert_eq!(stats(&g, id), (2, 1));
        }
        let late = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        settle(&mut g);
        assert_eq!(stats(&g, late), (2, 2));
        assert_eq!(stats(&g, source), (power + 4, toughness + 3));
        g.state.step = Step::End;
        passes(&mut g);
        assert_eq!(stats(&g, source), (power, toughness));
        assert_eq!(stats(&g, ally), (2, 2));
    }
}
