use crate::{
    activation,
    flows::cast_x,
    forks::{aim, branch},
    passes,
    support::*,
    target_card,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Graveyard, Hand, Library};
use rustmage_core::{cards::*, engine::*};

#[test]
fn blast_of_genius_needs_a_live_target_before_the_private_draw_and_discard() {
    let mut g = scenario(P);
    let giant = put(&mut g, Q, "Hill Giant", Battlefield);
    let blast = put(&mut g, P, "Blast of Genius", Hand);
    let split = put(&mut g, P, "Fire // Ice", Library);
    let x = put(&mut g, P, "Silver Scrutiny", Library);
    let land = put(&mut g, P, "Island", Library);
    cast(&mut g, blast, Some(Target::Card(giant)));
    let mut stale = g.clone();
    stale.move_object(giant, Hand);
    stale.move_object(giant, Battlefield);
    settle(&mut stale);
    assert_eq!(stale.state.players[P.index()].cards_drawn_this_turn, 0);
    assert_eq!(stale.object_view(giant).damage, 0);
    passes(&mut g);
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 3);
    assert_eq!(g.object_view(giant).damage, 0);
    reject(&mut g, Action::Pass);
    for (card, damage) in [(split, 4), (x, 2), (land, 0)] {
        let mut discarded = g.clone();
        assert!(g.observe(P).objects.iter().any(|o| o.id == card));
        assert!(!g.observe(Q).objects.iter().any(|o| o.id == card));
        branch(&mut discarded, Action::Discard { card });
        assert_eq!(discarded.object_view(card).zone, Graveyard);
        assert_eq!(discarded.hand_count(P), 2);
        if damage >= 3 {
            assert_eq!(discarded.object_view(giant).zone, Graveyard);
        } else {
            assert_eq!(discarded.object_view(giant).damage, damage);
        }
    }
}

#[test]
fn debt_to_the_deathless_gains_the_actual_loss_after_doubling_and_copying_x() {
    for (x, double) in [(0, false), (3, false), (2, true)] {
        let mut g = scenario(Q);
        if double {
            put(&mut g, Q, "Bloodletter of Aclazotz", Battlefield);
        }
        let debt = put(&mut g, Q, "Debt to the Deathless", Hand);
        g.state.players[Q.index()].mana = [1, 0, 2, 0, 0, x + 1];
        reject(&mut g, Action::AnnounceCast { card: debt });
        g.state.players[Q.index()].mana = [2, 0, 2, 0, 0, x];
        cast_x(&mut g, debt, x, &[]);
        assert_eq!(g.state.players[Q.index()].mana, [0; 6]);
        let original = g.state.stack.last().unwrap().clone();
        let copy = g.allocate_spell_copy(&original, Q);
        g.state.stack.push(copy);
        let amount = i128::from(x) * if double { 4 } else { 2 };
        for n in [1, 2] {
            passes(&mut g);
            assert_eq!(g.state.players[P.index()].life, 20 - n * amount);
            assert_eq!(g.state.players[Q.index()].life, 20 + n * amount);
        }
    }
}

#[test]
fn dragonshift_preserves_artifacts_and_modifiers_but_overwrites_earlier_abilities() {
    let mut g = scenario(P);
    let food = put(&mut g, P, "Gingerbrute", Battlefield);
    let protected = put(&mut g, P, "Cerulean Drake", Battlefield);
    let enemy = put(&mut g, Q, "Bear Cub", Battlefield);
    let spell = put(&mut g, P, "Dragonshift", Hand);
    g.add_counter(food, CounterKind::PlusOne, 1);
    let pump = put(&mut g, P, "Rush of Adrenaline", Hand);
    cast(&mut g, pump, Some(Target::Card(food)));
    settle(&mut g);
    assert!(
        g.keywords(food)
            .contains(Keywords::TRAMPLE.union(Keywords::HASTE))
    );
    g.state.players[P.index()].mana = [0, 1, 0, 1, 0, 1];
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, target_card(protected));
    reject(&mut g, target_card(enemy));
    aim(&mut g, Target::Card(food));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(food).kinds, CREATURE_KIND | ARTIFACT_KIND);
    assert_eq!(g.object_view(food).colors, colors::RED | colors::BLUE);
    assert!(g.has_subtype(food, "Dragon"));
    assert!(g.has_subtype(food, "Food"));
    assert!(!g.has_subtype(food, "Golem"));
    assert_eq!(stats(&g, food), (7, 6));
    assert_eq!(g.keywords(food), Keywords::FLYING);
    assert_eq!(stats(&g, protected), (1, 1));
    g.state.players[P.index()].mana = [8; 6];
    reject(&mut g, activation(food, 0));
    let late = put(&mut g, P, "Rush of Adrenaline", Hand);
    cast(&mut g, late, Some(Target::Card(food)));
    settle(&mut g);
    assert!(
        g.keywords(food)
            .contains(Keywords::TRAMPLE.union(Keywords::FLYING))
    );
    assert_eq!(stats(&g, food), (9, 7));
    g.finish_cleanup();
    assert_eq!(stats(&g, food), (2, 2));
    assert!(g.has_subtype(food, "Golem"));
    assert!(g.keywords(food).contains(Keywords::HASTE));
}

#[test]
fn overloaded_dragonshift_transforms_the_protected_team_at_resolution_without_targeting() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Dragonshift", Hand);
    let overload = Action::AnnounceOverload {
        card,
        face: CastFace::Normal,
        flash_surcharge: false,
        origin: PaidCastOrigin::Ordinary,
    };
    let price = [0, 2, 0, 2, 0, 3];
    g.state.players[P.index()].mana = [0, 2, 0, 1, 0, 4];
    reject(&mut g, overload.clone());
    g.state.players[P.index()].mana = price;
    let mut empty = g.clone();
    act(&mut empty, overload.clone());
    pay(&mut empty);
    settle(&mut empty);
    assert_eq!(empty.object_view(card).zone, Graveyard);
    let drake = put(&mut g, P, "Cerulean Drake", Battlefield);
    let enemy = put(&mut g, Q, "Bear Cub", Battlefield);
    branch(&mut g, overload);
    branch(&mut g, Action::PayCosts { payment: price });
    assert!(g.state.stack[0].targets.is_empty());
    assert_eq!(g.state.stack[0].mana_value(), 3);
    let response = put(&mut g, P, "Bear Cub", Battlefield);
    settle(&mut g);
    let late = put(&mut g, P, "Bear Cub", Battlefield);
    for id in [drake, response] {
        assert_eq!(stats(&g, id), (4, 4));
        assert_eq!(g.keywords(id), Keywords::FLYING);
        assert_eq!(g.object_view(id).colors, colors::BLUE | colors::RED);
        assert!(g.has_subtype(id, "Dragon"));
    }
    for id in [enemy, late] {
        assert_eq!(stats(&g, id), (2, 2));
        assert!(!g.has_subtype(id, "Dragon"));
    }
    g.finish_cleanup();
    assert_eq!(stats(&g, drake), (1, 1));
    assert!(g.keywords(drake).contains(Keywords::PROTECTION_RED));
}

#[test]
fn gaze_of_granite_checks_copy_costs_both_sides_and_animated_lands() {
    let mut g = scenario(P);
    let bear = put(&mut g, P, "Bear Cub", Battlefield);
    let stone = put(&mut g, Q, "Mind Stone", Battlefield);
    let giant = put(&mut g, Q, "Hill Giant", Battlefield);
    let land = put(&mut g, P, "Mutavault", Battlefield);
    let warden = put(&mut g, P, "Kin-Tree Warden", Battlefield);
    let copy = put(&mut g, P, "Quasiduplicate", Hand);
    cast(&mut g, copy, Some(Target::Card(bear)));
    settle(&mut g);
    let copied = g.controlled_token_ids(P).next().unwrap();
    let soldiers = put(&mut g, P, "Raise the Alarm", Hand);
    cast(&mut g, soldiers, None);
    settle(&mut g);
    assert_eq!(g.controlled_token_ids(P).count(), 3);
    for (source, index) in [(land, 1), (warden, 0)] {
        act(&mut g, activation(source, index));
        pay(&mut g);
        settle(&mut g);
    }
    assert!(g.is_creature(land));
    let gaze = put(&mut g, P, "Gaze of Granite", Hand);
    for x in [0, 2] {
        let mut swept = g.clone();
        cast_x(&mut swept, gaze, x, &[]);
        settle(&mut swept);
        if x == 0 {
            assert_eq!(swept.controlled_token_ids(P).collect::<Vec<_>>(), [copied]);
        } else {
            assert_eq!(swept.controlled_token_ids(P).count(), 0);
        }
        for id in [bear, stone] {
            assert_eq!(
                swept.object_view(id).zone,
                if x == 0 { Battlefield } else { Graveyard }
            );
        }
        for id in [land, giant, warden] {
            assert_eq!(swept.object_view(id).zone, Battlefield);
        }
        assert_eq!(swept.object_view(warden).tapped, x == 2);
    }
}
