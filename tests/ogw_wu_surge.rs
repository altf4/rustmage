//! Pay actual surge prices and compare them with ordinary casts.
use crate::ogw_wu_support::*;
use rustmage::PaidCastOrigin;

fn surge(g: &Game, id: CardId, cost: ManaCost) -> Action {
    Action::AnnouncePrintedManaAlternative {
        object: g.object_ref(id),
        face: CastFace::Normal,
        cost,
        flash_surcharge: false,
        origin: PaidCastOrigin::Ordinary,
    }
}

fn cast_surge(g: &mut Game, id: CardId, cost: ManaCost, aim: Option<Target>) {
    let player = g.actor().unwrap();
    let mut payment = cost.colored;
    payment[5] += cost.generic;
    g.state.players[player.index()].mana = payment;
    let route = surge(g, id, cost);
    reject(g, Action::AnnounceCast { card: id });
    branch(g, route);
    if let Some(target) = aim {
        act(g, Action::ChooseTarget { target });
    }
    finish_targets(g);
    act(g, Action::PayCosts { payment });
    assert_eq!(g.state.players[player.index()].mana, [0; 6]);
    let receipt = g.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(receipt.printed_mana_alternative, Some(cost));
    assert_eq!(receipt.payment, payment);
}

fn qualify(g: &mut Game) -> CardId {
    let first = cast_from_hand(g, "Ornithopter", None);
    settle(g);
    first
}

#[test]
fn analysis_can_give_either_player_two_cards_even_on_the_opponents_turn() {
    let mut g = scenario(Q);
    qualify(&mut g);
    act(&mut g, Action::Pass);
    let id = named(&mut g, P, "Comparative Analysis", Zone::Hand);
    let cost = ManaCost::with_symbols(2, &[ChoiceColor::Blue]);
    let route = surge(&g, id, cost);
    reject(&mut g, route);
    let mut ordinary = g.clone();
    cast(&mut ordinary, id, Some(Target::Player(P)));
    settle(&mut ordinary);
    assert_eq!(ordinary.hand_count(P), 2);
    cast_from_hand(&mut g, "Shock", Some(Target::Player(Q)));
    cast_surge(&mut g, id, cost, Some(Target::Player(Q)));
    settle(&mut g);
    assert_eq!(g.hand_count(Q), 2);
    assert_eq!(g.hand_count(P), 0);
    assert_eq!(g.state.players[1].life, 18);
}

#[test]
fn membrane_never_taps_and_stops_only_normal_untaps_while_attached() {
    let mut g = scenario(P);
    qualify(&mut g);
    let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let aura = named(&mut g, P, "Containment Membrane", Zone::Hand);
    cast_surge(&mut g, aura, ManaCost::BLUE, Some(Target::Card(bear)));
    settle(&mut g);
    assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(bear)));
    assert!(!g.object_view(bear).tapped);
    g.state.objects[bear as usize].tapped = true;
    g.state.active = Q;
    g.untap_active_player();
    assert!(g.object_view(bear).tapped);
    g.record_control(g.object_ref(bear), P, None);
    g.state.active = P;
    g.untap_active_player();
    assert!(g.object_view(bear).tapped);
    let mut gone = g.clone();
    gone.move_object(aura, Zone::Graveyard);
    gone.untap_active_player();
    assert!(!gone.object_view(bear).tapped);
    g.state.players[0].mana = [8; 6];
    cast_from_hand(&mut g, "Refocus", Some(Target::Card(bear)));
    settle(&mut g);
    assert!(!g.object_view(bear).tapped);
}

#[test]
fn crush_returns_nonlands_to_owners_and_only_actual_surge_leaves_an_octopus() {
    let mut root = scenario(P);
    let first = qualify(&mut root);
    let land = put(&mut root, Q, "Forest", Zone::Battlefield);
    let borrowed = put(&mut root, Q, "Bear Cub", Zone::Battlefield);
    root.record_control(root.object_ref(borrowed), P, None);
    let gear = put(&mut root, Q, "Short Bow", Zone::Battlefield);
    root.create_tokens(P, Card::from_catalogue_id(5258), 1, false);
    let card = named(&mut root, P, "Crush of Tentacles", Zone::Hand);
    for reduced in [false, true] {
        let mut g = root.clone();
        if reduced {
            cast_surge(
                &mut g,
                card,
                ManaCost::with_symbols(3, &[ChoiceColor::Blue; 2]),
                None,
            );
        } else {
            g.state.players[0].mana = [0, 2, 0, 0, 0, 4];
            cast(&mut g, card, None);
            assert_eq!(g.state.players[0].mana, [0; 6]);
        }
        settle(&mut g);
        assert!(g.on_battlefield(land));
        for id in [first, borrowed, gear] {
            assert_eq!(g.object_view(id).zone, Zone::Hand);
        }
        assert_eq!(g.hand_count(P), 1);
        assert_eq!(g.hand_count(Q), 2);
        let tokens: Vec<_> = g.controlled_token_ids(P).collect();
        assert_eq!(tokens.len(), usize::from(reduced));
        if reduced {
            let octopus = g.object_view(tokens[0]);
            assert!(octopus.has_subtype("Octopus"));
            assert_eq!(
                (octopus.power, octopus.toughness, octopus.colors),
                (8, 8, colors::BLUE)
            );
            assert!(!octopus.card.has_rules_abilities());
        }
    }
}

#[test]
fn grip_skips_exactly_one_untap_even_for_an_already_tapped_creature() {
    let mut g = scenario(P);
    qualify(&mut g);
    let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let spell = named(&mut g, P, "Grip of the Roil", Zone::Hand);
    cast_surge(
        &mut g,
        spell,
        ManaCost::with_symbols(1, &[ChoiceColor::Blue]),
        Some(Target::Card(bear)),
    );
    let mut gone = g.clone();
    gone.move_object(bear, Zone::Hand);
    settle(&mut gone);
    assert_eq!(gone.hand_count(P), 0);
    for tapped in [false, true] {
        let mut child = g.clone();
        child.state.objects[bear as usize].tapped = tapped;
        settle(&mut child);
        assert_eq!(child.hand_count(P), 1);
        assert!(child.object_view(bear).tapped);
        child.finish_cleanup();
        assert_eq!(child.state.active, Q);
        assert!(child.object_view(bear).tapped);
        child.finish_cleanup();
        child.finish_cleanup();
        assert!(!child.object_view(bear).tapped);
    }
}

#[test]
fn avenger_costs_five_normally_and_three_after_another_spell() {
    let mut g = scenario(P);
    let id = named(&mut g, P, "Jwar Isle Avenger", Zone::Hand);
    let cost = ManaCost::with_symbols(2, &[ChoiceColor::Blue]);
    let route = surge(&g, id, cost);
    reject(&mut g, route);
    let mut ordinary = g.clone();
    ordinary.state.players[0].mana = [0, 1, 0, 0, 0, 4];
    cast(&mut ordinary, id, None);
    qualify(&mut g);
    cast_surge(&mut g, id, cost, None);
    for world in [&mut g, &mut ordinary] {
        settle(world);
        assert_eq!(world.state.players[0].mana, [0; 6]);
        assert_eq!(stats(world, id), (3, 3));
        assert!(world.keywords(id).contains(Keywords::FLYING));
    }
}

#[test]
fn denial_counters_a_creature_even_after_negate_resolves_against_it() {
    let mut g = scenario(P);
    let creature = cast_from_hand(&mut g, "Bear Cub", None);
    act(&mut g, Action::Pass);
    cast_from_hand(&mut g, "Shock", Some(Target::Player(P)));
    let denial = named(&mut g, Q, "Overwhelming Denial", Zone::Hand);
    cast_surge(
        &mut g,
        denial,
        ManaCost::with_symbols(0, &[ChoiceColor::Blue; 2]),
        Some(Target::Spell(creature)),
    );
    act(&mut g, Action::Pass);
    cast_from_hand(&mut g, "Negate", Some(Target::Spell(denial)));
    passes(&mut g);
    assert_eq!(g.object_view(denial).zone, Zone::Stack);
    settle(&mut g);
    assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(g.state.players[0].life, 18);
}
