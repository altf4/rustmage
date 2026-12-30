//! Planeswalker abilities, creature and enchantment triggers, and attachment identity.
use crate::{
    iko::{aim, branch},
    ogw_br_cards::*,
    support::*,
};
use rustmage_core::{cards::*, engine::*};

const CHANDRA: &str = "Chandra, Flamecaller";

fn end(g: &mut Game) {
    g.begin_step(Step::End);
    g.prepare_triggers();
    settle(g);
}

#[test]
fn flamecaller_exiles_every_actual_hasty_elemental_after_control_changes_and_departure() {
    for doubled in [false, true] {
        let mut g = scenario(P);
        let walker = enter(&mut g, CHANDRA);
        assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 4);
        if doubled {
            put(&mut g, P, "Anointed Procession", Zone::Battlefield);
        }
        act(&mut g, activation(walker, 0));
        finish_payment(&mut g);
        assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 5);
        settle(&mut g);
        reject(&mut g, activation(walker, 1));
        let tokens: Vec<_> = g.controlled_token_ids(P).collect();
        assert_eq!(tokens.len(), if doubled { 4 } else { 2 });
        for &id in &tokens {
            assert_eq!(stats(&g, id), (3, 1));
            assert_eq!(g.object_view(id).colors, colors::RED);
            assert!(g.has_subtype(id, "Elemental"));
            assert!(g.keywords(id).contains(Keywords::HASTE));
            assert!(!g.keywords(id).contains(Keywords::TRAMPLE));
        }
        g.change_controller(g.object_ref(tokens[0]), Q);
        g.move_object(walker, Zone::Exile);
        end(&mut g);
        for id in tokens {
            assert!(!g.on_battlefield(id));
        }
        assert_eq!(g.state.players[0].life, 20);
        assert_eq!(g.state.players[1].life, 20);
    }
}

#[test]
fn flamecaller_discards_the_whole_hand_privately_and_draws_one_more_even_from_zero() {
    for count in [0, 2] {
        let mut g = scenario(P);
        let walker = enter(&mut g, CHANDRA);
        let hand: Vec<_> = ["Mountain", "Bear Cub"]
            .iter()
            .take(count)
            .map(|name| put(&mut g, P, name, Zone::Hand))
            .collect();
        let spare = put(&mut g, Q, "Forest", Zone::Hand);
        act(&mut g, activation(walker, 1));
        finish_payment(&mut g);
        passes(&mut g);
        for &card in &hand {
            assert_eq!(g.hand_count(P), count);
            assert!(g.observe(Q).objects.iter().all(|o| !hand.contains(&o.id)));
            branch(&mut g, Action::Discard { card });
        }
        settle(&mut g);
        assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 4);
        for card in hand {
            assert_eq!(g.object_view(card).zone, Zone::Graveyard);
        }
        assert_eq!(g.hand_count(P), count + 1);
        assert_eq!(g.object_view(spare).zone, Zone::Hand);
    }
}

#[test]
fn flamecaller_pays_x_loyalty_first_and_sweeps_both_sides_even_when_x_is_all() {
    for amount in [0, 2, 4] {
        let mut g = scenario(P);
        let walker = enter(&mut g, CHANDRA);
        let own = put(&mut g, P, "Aegis Turtle", Zone::Battlefield);
        let other = put(&mut g, Q, "Colossal Dreadmaw", Zone::Battlefield);
        act(&mut g, activation(walker, 2));
        reject(&mut g, Action::ChooseSourceCounterAmount { amount: 5 });
        branch(&mut g, Action::ChooseSourceCounterAmount { amount });
        finish_payment(&mut g);
        if amount == 4 {
            assert_eq!(g.object_view(walker).zone, Zone::Graveyard);
        } else {
            assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 4 - amount);
        }
        settle(&mut g);
        for creature in [own, other] {
            assert_eq!(g.object_view(creature).damage, i128::from(amount));
        }
        assert_eq!((g.state.players[0].life, g.state.players[1].life), (20, 20));
    }
}

#[test]
fn oath_targets_an_enemy_then_checks_for_any_earlier_planeswalker_entry_once() {
    for entered in [false, true] {
        let mut g = scenario(P);
        if entered {
            for name in ["Narset, Parter of Veils", CHANDRA] {
                let walker = enter(&mut g, name);
                g.move_object(walker, Zone::Exile);
            }
        }
        let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let turtle = put(&mut g, Q, "Aegis Turtle", Zone::Battlefield);
        put(&mut g, Q, "Leyline of Sanctity", Zone::Battlefield);
        play(&mut g, "Oath of Chandra", None);
        passes(&mut g);
        reject(&mut g, aim_at(Target::Card(bear)));
        reject(&mut g, aim_at(Target::Player(Q)));
        aim(&mut g, Target::Card(turtle));
        settle(&mut g);
        assert_eq!(g.object_view(turtle).damage, 3);
        end(&mut g);
        let expected = if entered { 18 } else { 20 };
        assert_eq!(g.state.players[1].life, expected);
        g.state.active = Q;
        g.begin_turn();
        end(&mut g);
        assert_eq!(g.state.players[1].life, expected);
    }
}

#[test]
fn embodiment_targets_a_controlled_land_before_the_optional_temporary_animation() {
    let mut g = scenario(P);
    let source = enter(&mut g, "Embodiment of Fury");
    assert_eq!(stats(&g, source), (4, 3));
    assert!(g.keywords(source).contains(Keywords::TRAMPLE));
    let land = put(&mut g, P, "Island", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Forest", Zone::Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    g.state.objects[land as usize].tapped = true;
    g.add_counter(land, CounterKind::PlusOne, 1);
    let entering = put(&mut g, P, "Mountain", Zone::Hand);
    act(&mut g, Action::PlayLand { card: entering });
    for id in [enemy, bear] {
        reject(&mut g, aim_at(Target::Card(id)));
    }
    assert!(g.legal_actions().contains(&aim_at(Target::Card(entering))));
    aim(&mut g, Target::Card(land));
    passes(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert!(!decline.object_view(land).is_creature());
    branch(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert_eq!(stats(&g, land), (4, 4));
    assert!(g.object_view(land).tapped);
    assert!(g.has_subtype(land, "Island") && g.has_subtype(land, "Elemental"));
    assert!(
        g.keywords(land)
            .contains(Keywords::HASTE.union(Keywords::TRAMPLE))
    );
    assert!(!g.keywords(bear).contains(Keywords::TRAMPLE));
    g.move_object(source, Zone::Exile);
    assert!(g.keywords(land).contains(Keywords::HASTE));
    assert!(!g.keywords(land).contains(Keywords::TRAMPLE));
    g.finish_cleanup();
    assert!(!g.object_view(land).is_creature() && !g.has_subtype(land, "Elemental"));
    assert_eq!(g.counter_count(land, CounterKind::PlusOne), 1);
}

#[test]
fn dark_dwellers_can_decline_or_cast_their_own_small_spell_free_and_exile_it() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Divination", Zone::Graveyard);
    let enemy = put(&mut g, Q, "Shock", Zone::Graveyard);
    let large = put(&mut g, P, "Day of Judgment", Zone::Graveyard);
    let creature = put(&mut g, P, "Bear Cub", Zone::Graveyard);
    let source = play(&mut g, "Goblin Dark-Dwellers", None);
    passes(&mut g);
    assert_eq!(stats(&g, source), (4, 4));
    assert!(g.keywords(source).contains(Keywords::MENACE));
    for id in [enemy, large, creature] {
        reject(&mut g, aim_at(Target::Card(id)));
    }
    aim(&mut g, Target::Card(spell));
    let mut stale = g.clone();
    stale.move_object(spell, Zone::Hand);
    stale.move_object(spell, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(spell).zone, Zone::Graveyard);
    g.state.players[0].mana = [0; 6];
    passes(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::FinishResolutionCasts);
    settle(&mut decline);
    assert_eq!(decline.object_view(spell).zone, Zone::Graveyard);
    let object = g.object_ref(spell);
    branch(
        &mut g,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    finish_payment(&mut g);
    if g.legal_actions().contains(&Action::FinishResolutionCasts) {
        act(&mut g, Action::FinishResolutionCasts);
    }
    assert_eq!(g.object_view(spell).zone, Zone::Stack);
    let mut denied = g.clone();
    act(&mut denied, Action::Pass);
    let counter = put(&mut denied, Q, "Negate", Zone::Hand);
    cast(&mut denied, counter, Some(Target::Spell(spell)));
    settle(&mut denied);
    assert_eq!(denied.object_view(spell).zone, Zone::Exile);
    assert_eq!(denied.hand_count(P), 0);
    settle(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Exile);
    assert_eq!(g.hand_count(P), 2);
}

#[test]
fn kalitas_replaces_only_opposing_nontoken_deaths_and_can_sacrifice_the_zombie_or_another_vampire()
{
    let mut g = scenario(P);
    let source = enter(&mut g, "Kalitas, Traitor of Ghet");
    assert_eq!(stats(&g, source), (3, 4));
    assert!(g.keywords(source).contains(Keywords::LIFELINK));
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut g, Q, "Walking Corpse", Zone::Battlefield);
    reject(&mut g, activation(source, 0));
    g.create_tokens(Q, Card::from_catalogue_id(5258), 1, false);
    let mut wiped = g.clone();
    play(&mut wiped, "Day of Judgment", None);
    settle(&mut wiped);
    assert_eq!(wiped.object_view(source).zone, Zone::Graveyard);
    assert_eq!(wiped.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(wiped.object_view(foe).zone, Zone::Exile);
    assert_eq!(wiped.controlled_token_ids(P).count(), 1);
    play(&mut g, "Murder", Some(Target::Card(foe)));
    passes(&mut g);
    assert_eq!(g.object_view(foe).zone, Zone::Exile);
    assert!(g.state.stack.is_empty());
    let zombie = g.controlled_token_ids(P).next().unwrap();
    assert_eq!(stats(&g, zombie), (2, 2));
    assert!(g.has_subtype(zombie, "Zombie") && !g.object_view(zombie).tapped);
    assert_eq!(g.object_view(zombie).colors, colors::BLACK);
    let vampire = put(&mut g, P, "Vampire Envoy", Zone::Battlefield);
    let enemy = g.controlled_token_ids(Q).next().unwrap();
    for (id, power) in [(zombie, 5), (vampire, 7)] {
        g.state.players[0].mana = [0, 0, 1, 0, 0, 2];
        act(&mut g, activation(source, 0));
        for wrong in [source, bear, enemy] {
            let invalid = cost(&g, wrong);
            reject(&mut g, invalid);
        }
        let sacrifice = cost(&g, id);
        branch(&mut g, sacrifice);
        finish_payment(&mut g);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        assert!(!g.on_battlefield(id));
        let mut blink = g.clone();
        blink.move_object(source, Zone::Exile);
        blink.move_object(source, Zone::Battlefield);
        settle(&mut blink);
        assert_eq!(stats(&blink, source), (3, 4));
        settle(&mut g);
        assert_eq!(stats(&g, source), (power, power + 1));
    }
    assert_eq!(g.counter_count(source, CounterKind::PlusOne), 4);
    assert_eq!(g.object_view(vampire).zone, Zone::Graveyard);
}

#[test]
fn toll_collector_moves_only_friendly_equipment_at_sorcery_speed_to_its_exact_self() {
    let mut g = scenario(P);
    let source = enter(&mut g, "Kazuul's Toll Collector");
    assert_eq!(stats(&g, source), (3, 2));
    let donor = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let blade = put(&mut g, P, "Bonesplitter", Zone::Battlefield);
    let foreign = put(&mut g, Q, "Bonesplitter", Zone::Battlefield);
    let trinket = put(&mut g, P, "Manalith", Zone::Battlefield);
    assert!(g.attach_equipment(g.object_ref(blade), g.object_ref(donor)));
    g.state.players[0].mana = [0; 6];
    let mut combat = g.clone();
    combat.state.step = Step::BeginCombat;
    reject(&mut combat, activation(source, 0));
    act(&mut g, activation(source, 0));
    for bad in [source, trinket, foreign] {
        reject(&mut g, aim_at(Target::Card(bad)));
    }
    aim(&mut g, Target::Card(blade));
    finish_payment(&mut g);
    reject(&mut g, activation(source, 0));
    let mut blink = g.clone();
    blink.move_object(source, Zone::Exile);
    blink.move_object(source, Zone::Battlefield);
    settle(&mut blink);
    assert_eq!(
        blink.object_view(blade).attached_to,
        Some(blink.object_ref(donor))
    );
    settle(&mut g);
    assert_eq!(g.object_view(blade).attached_to, Some(g.object_ref(source)));
    assert_eq!(stats(&g, source), (5, 2));
    assert_eq!(stats(&g, donor), (2, 2));
    act(&mut g, activation(source, 0));
    aim(&mut g, Target::Card(blade));
    finish_payment(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, source), (5, 2));
}

#[test]
fn visions_prevents_blocking_and_charges_the_damage_dealers_controller_after_a_fight() {
    let mut g = scenario(P);
    let dealer = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let fighter = put(&mut g, P, "Colossal Dreadmaw", Zone::Battlefield);
    let land = put(&mut g, Q, "Mountain", Zone::Battlefield);
    let aura = ogw(&mut g, P, "Visions of Brutality", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: aura });
    reject(&mut g, aim_at(Target::Card(land)));
    assert!(g.legal_actions().contains(&aim_at(Target::Card(fighter))));
    aim(&mut g, Target::Card(dealer));
    pay(&mut g);
    settle(&mut g);
    let mut combat = g.clone();
    blockers(&mut combat, fighter);
    reject(
        &mut combat,
        Action::Block {
            blocker: dealer,
            attacker: fighter,
        },
    );
    let fight = put(&mut g, P, "Prey Upon", Zone::Hand);
    announce(
        &mut g,
        fight,
        &[Target::Card(fighter), Target::Card(dealer)],
    );
    passes(&mut g);
    assert_eq!(g.object_view(fighter).damage, 3);
    assert_eq!(g.object_view(dealer).zone, Zone::Graveyard);
    assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.state.stack[0].source.unwrap().id, aura);
    settle(&mut g);
    assert_eq!((g.state.players[0].life, g.state.players[1].life), (20, 17));
    assert_eq!(g.state.players[1].damage_received_this_turn, 0);
}
