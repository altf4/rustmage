//! Eldraine Planeswalker and Brawl cards in paid play.
use crate::common::*;

fn knights(g: &Game, count: usize) {
    let made = tokens(g, P0);
    assert_eq!(made.len(), count);
    for token in made {
        assert!(token.has_subtype("Knight"));
        assert_eq!((token.colors, stats(g, token.id)), (1, (2, 2)));
        assert!(token.keywords.contains(Keywords::VIGILANCE));
        assert!(!token.tapped);
    }
}

#[test]
fn garrison_griffin_lifts_a_knight_and_mace_tracks_charges_when_moved() {
    let mut g = scenario(P0);
    let griffin = put(&mut g, P0, "Garrison Griffin", Zone::Battlefield);
    let mace = put(&mut g, P0, "Mace of the Valiant", Zone::Hand);
    let knight = put(&mut g, P0, "Knight of the Keep", Zone::Hand);
    let rival = put(&mut g, P1, "Knight of the Keep", Zone::Hand);
    assert_eq!(stats(&g, griffin), (2, 2));
    assert!(g.keywords(griffin).contains(Keywords::FLYING));
    cast(&mut g, mace, None);
    settle(&mut g);
    g.move_object(rival, Zone::Battlefield);
    g.prepare_triggers();
    assert!(g.state.stack.is_empty());
    assert_eq!(g.counter_count(mace, CounterKind::Charge), 0);
    cast(&mut g, knight, None);
    settle(&mut g);
    assert_eq!(g.counter_count(mace, CounterKind::Charge), 1);
    branch(&mut g, activate(mace, 0));
    reject(&mut g, target(rival));
    aim(&mut g, Target::Card(knight));
    assert_eq!(g.mana_payment_domain().unwrap().generic, 3);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, knight), (4, 3));
    assert!(g.keywords(knight).contains(Keywords::VIGILANCE));
    let ally = put(&mut g, P0, "Bear Cub", Zone::Hand);
    cast(&mut g, ally, None);
    settle(&mut g);
    assert_eq!(g.counter_count(mace, CounterKind::Charge), 2);
    assert_eq!(stats(&g, knight), (5, 4));
    branch(&mut g, activate(mace, 0));
    aim(&mut g, Target::Card(griffin));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, knight), (3, 2));
    assert!(!g.keywords(knight).contains(Keywords::VIGILANCE));
    assert_eq!(stats(&g, griffin), (4, 4));
    attack(&mut g, &[griffin]);
    assert!(!g.object_view(griffin).tapped);
    reject(&mut g, target(ally));
    reject(&mut g, target(rival));
    aim(&mut g, Target::Card(knight));
    settle(&mut g);
    assert!(g.keywords(knight).contains(Keywords::FLYING));
    reject(&mut g, activate(mace, 0));
    g.state.step = Step::End;
    pass_pair(&mut g);
    assert!(!g.keywords(knight).contains(Keywords::FLYING));
}

#[test]
fn silverwing_squadron_counts_its_new_vigilant_knight_on_attack() {
    let mut g = scenario(P0);
    let ally = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    put(&mut g, P1, "Bear Cub", Zone::Battlefield);
    let squad = put(&mut g, P0, "Silverwing Squadron", Zone::Battlefield);
    assert_eq!(stats(&g, squad), (2, 2));
    assert!(
        g.keywords(squad)
            .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
    );
    attack(&mut g, &[squad]);
    assert!(!g.object_view(squad).tapped);
    knights(&g, 0);
    settle(&mut g);
    knights(&g, 1);
    assert_eq!(stats(&g, squad), (3, 3));
    g.move_object(ally, Zone::Graveyard);
    assert_eq!(stats(&g, squad), (2, 2));
    g.move_object(squad, Zone::Graveyard);
    assert_eq!(stats(&g, squad), (1, 1));
}

#[test]
fn faerie_formation_draws_after_creating_a_flyer_alongside_okos_accomplices() {
    let mut g = scenario(P0);
    let ally = put(&mut g, P0, "Oko's Accomplices", Zone::Hand);
    let formation = put(&mut g, P0, "Faerie Formation", Zone::Hand);
    cast_exact(&mut g, ally, None, [0, 1, 0, 0, 0, 2]);
    settle(&mut g);
    cast_exact(&mut g, formation, None, [4, 1, 0, 0, 0, 0]);
    settle(&mut g);
    assert_eq!(stats(&g, ally), (2, 3));
    assert_eq!(stats(&g, formation), (5, 4));
    for id in [ally, formation] {
        assert!(g.keywords(id).contains(Keywords::FLYING));
        assert!(g.object_view(id).has_subtype("Faerie"));
    }
    branch(&mut g, activate(formation, 0));
    reject(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 0, 0, 0, 4],
        },
    );
    branch(
        &mut g,
        Action::PayCosts {
            payment: [0, 1, 0, 0, 0, 3],
        },
    );
    assert_eq!(g.hand_count(P0), 0);
    g.move_object(formation, Zone::Graveyard);
    settle(&mut g);
    let made = tokens(&g, P0);
    assert_eq!(made.len(), 1);
    assert_eq!((made[0].colors, stats(&g, made[0].id)), (2, (1, 1)));
    assert!(made[0].has_subtype("Faerie") && made[0].keywords.contains(Keywords::FLYING));
    assert_eq!(g.hand_count(P0), 1);
}

#[test]
fn shimmer_dragon_requires_four_artifacts_for_hexproof_and_two_untapped_to_draw() {
    let mut g = scenario(P0);
    let dragon = put(&mut g, P0, "Shimmer Dragon", Zone::Battlefield);
    let bear = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    let rival = put(&mut g, P1, "Short Bow", Zone::Battlefield);
    let bounce = put(&mut g, P1, "Unsummon", Zone::Hand);
    let gear = put(&mut g, P0, "Short Bow", Zone::Battlefield);
    let tapped = put(&mut g, P0, "Short Bow", Zone::Battlefield);
    g.state.objects[tapped as usize].tapped = true;
    assert_eq!(stats(&g, dragon), (5, 6));
    assert!(g.keywords(dragon).contains(Keywords::FLYING));
    reject(&mut g, activate(dragon, 0));
    let sick = put(&mut g, P0, "Corridor Monitor", Zone::Battlefield);
    g.state.objects[sick as usize].summoning_sick = true;
    let check = |game: &Game, protected: bool| {
        assert_eq!(
            game.keywords(dragon).contains(Keywords::HEXPROOF),
            protected
        );
        let mut response = game.clone();
        act(&mut response, Action::Pass);
        act(&mut response, Action::AnnounceCast { card: bounce });
        assert_eq!(
            response.legal_actions().contains(&target(dragon)),
            !protected
        );
    };
    check(&g, false);
    let fourth = put(&mut g, P0, "Short Bow", Zone::Battlefield);
    check(&g, true);
    branch(&mut g, activate(dragon, 0));
    for card in [bear, rival, tapped] {
        let object = g.object_ref(card);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    let first = Action::ChooseAdditionalCost {
        object: g.object_ref(gear),
    };
    branch(&mut g, first.clone());
    reject(&mut g, first);
    additional(&mut g, &[sick]);
    assert!(g.object_view(gear).tapped && g.object_view(sick).tapped);
    assert!(!g.object_view(dragon).tapped);
    assert_eq!(g.hand_count(P0), 0);
    settle(&mut g);
    assert_eq!(g.hand_count(P0), 1);
    reject(&mut g, activate(dragon, 0));
    check(&g, true);
    g.move_object(fourth, Zone::Graveyard);
    check(&g, false);
}

#[test]
fn workshop_elders_offer_animation_and_grant_flying_to_controlled_artifact_creatures() {
    let mut g = scenario(P0);
    let elders = put(&mut g, P0, "Workshop Elders", Zone::Battlefield);
    let own = put(&mut g, P0, "Gingerbrute", Zone::Battlefield);
    let other = put(&mut g, P1, "Gingerbrute", Zone::Battlefield);
    let foe = put(&mut g, P1, "Short Bow", Zone::Battlefield);
    let gear = put(&mut g, P0, "Short Bow", Zone::Battlefield);
    assert_eq!(stats(&g, elders), (4, 4));
    assert!(g.keywords(own).contains(Keywords::FLYING));
    for id in [other, gear, elders] {
        assert!(!g.keywords(id).contains(Keywords::FLYING));
    }
    let mut theirs = g.clone();
    theirs.state.active = P1;
    theirs.state.priority = P1;
    theirs.begin_step(Step::BeginCombat);
    theirs.prepare_triggers();
    assert!(theirs.state.stack.is_empty());
    g.begin_step(Step::BeginCombat);
    g.prepare_triggers();
    for id in [own, other, foe, elders] {
        reject(&mut g, target(id));
    }
    aim(&mut g, Target::Card(gear));
    pass_pair(&mut g);
    let mut declined = g.clone();
    branch(&mut declined, Action::ChooseOptional { accept: false });
    settle(&mut declined);
    assert_eq!(declined.object_view(gear).kinds, 16);
    assert_eq!(declined.counter_count(gear, CounterKind::PlusOne), 0);
    branch(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert_eq!(g.counter_count(gear, CounterKind::PlusOne), 4);
    assert!(g.keywords(gear).contains(Keywords::FLYING));
    g.move_object(elders, Zone::Graveyard);
    g.state.step = Step::End;
    pass_pair(&mut g);
    assert!(!g.keywords(gear).contains(Keywords::FLYING));
    assert_eq!(g.object_view(gear).kinds, 17);
    assert_eq!(stats(&g, gear), (4, 4));
}

#[test]
fn thorn_mammoth_fights_optionally_on_entry_and_needs_its_exact_source() {
    let mut g = scenario(P0);
    let elephant = put(&mut g, P0, "Thorn Mammoth", Zone::Hand);
    let own = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    let first = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
    let second = put(&mut g, P1, "Hill Giant", Zone::Hand);
    cast(&mut g, elephant, None);
    pass_pair(&mut g);
    assert_eq!(stats(&g, elephant), (6, 6));
    assert!(g.keywords(elephant).contains(Keywords::TRAMPLE));
    reject(&mut g, target(own));
    reject(&mut g, target(elephant));
    let mut declined = g.clone();
    branch(&mut declined, Action::FinishTargets);
    settle(&mut declined);
    assert_eq!(declined.object_view(elephant).damage, 0);
    assert!(declined.on_battlefield(first));
    aim(&mut g, Target::Card(first));
    settle(&mut g);
    assert_eq!(g.object_view(first).zone, Zone::Graveyard);
    assert_eq!(g.object_view(elephant).damage, 2);
    g.move_object(second, Zone::Battlefield);
    g.prepare_triggers();
    assert!(g.state.stack.is_empty());
    let cub = put(&mut g, P0, "Bear Cub", Zone::Hand);
    cast(&mut g, cub, None);
    pass_pair(&mut g);
    aim(&mut g, Target::Card(second));
    let mut gone = g.clone();
    gone.move_object(elephant, Zone::Hand);
    settle(&mut gone);
    assert_eq!(gone.object_view(second).damage, 0);
    settle(&mut g);
    assert_eq!(g.object_view(second).zone, Zone::Graveyard);
    assert_eq!(g.object_view(elephant).damage, 5);
    assert_eq!(g.object_view(cub).damage, 0);
}

#[test]
fn alela_boosts_other_flyers_and_makes_one_faerie_per_artifact_or_enchantment_spell() {
    let mut g = scenario(P0);
    let alela = put(&mut g, P0, "Alela, Artful Provocateur", Zone::Hand);
    let flyer = put(&mut g, P0, "Oko's Accomplices", Zone::Battlefield);
    let rival = put(&mut g, P1, "Oko's Accomplices", Zone::Battlefield);
    let cub = put(&mut g, P0, "Bear Cub", Zone::Hand);
    let foe = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
    cast(&mut g, alela, None);
    settle(&mut g);
    assert!(
        g.keywords(alela).contains(
            Keywords::FLYING
                .union(Keywords::DEATHTOUCH)
                .union(Keywords::LIFELINK)
        )
    );
    assert_eq!(stats(&g, alela), (2, 3));
    assert_eq!(stats(&g, flyer), (3, 3));
    assert_eq!(stats(&g, rival), (2, 3));
    cast(&mut g, cub, None);
    settle(&mut g);
    assert_eq!(stats(&g, cub), (2, 2));
    assert!(tokens(&g, P0).is_empty());
    let bow = put(&mut g, P0, "Short Bow", Zone::Hand);
    cast(&mut g, bow, None);
    assert_eq!(g.state.stack.len(), 2);
    assert!(g.counter_stack_item(g.state.stack[0].id, false));
    settle(&mut g);
    assert_eq!(g.object_view(bow).zone, Zone::Graveyard);
    assert_eq!(tokens(&g, P0).len(), 1);
    let aura = put(&mut g, P0, "Charmed Sleep", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(foe)));
    pass_pair(&mut g);
    assert_eq!(g.object_view(aura).zone, Zone::Stack);
    let made = tokens(&g, P0);
    assert_eq!(made.len(), 2);
    settle(&mut g);
    for faerie in &made {
        assert!(faerie.has_subtype("Faerie") && faerie.keywords.contains(Keywords::FLYING));
        assert_eq!((faerie.colors, stats(&g, faerie.id)), (2, (2, 1)));
    }
    let armor = put(&mut g, P1, "Shining Armor", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, armor, None);
    settle(&mut g);
    assert_eq!(tokens(&g, P0).len(), 2);
    g.move_object(alela, Zone::Graveyard);
    assert_eq!(stats(&g, flyer), (2, 3));
    for faerie in &made {
        assert_eq!(stats(&g, faerie.id), (1, 1));
    }
}

#[test]
fn banish_checks_hand_origin_then_live_artifacts_and_enchantments_before_copying() {
    let mut g = scenario(P0);
    let spell = put(&mut g, P0, "Banish into Fable", Zone::Hand);
    let first = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
    let second = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    let third = put(&mut g, P1, "Short Bow", Zone::Battlefield);
    let land = put(&mut g, P1, "Forest", Zone::Battlefield);
    let enchantment = put(&mut g, P0, "Mirrormade", Zone::Battlefield);
    let gear = put(&mut g, P0, "Short Bow", Zone::Hand);
    branch(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, target(land));
    aim(&mut g, Target::Card(first));
    pay(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    let mut none = g.clone();
    none.move_object(enchantment, Zone::Graveyard);
    settle(&mut none);
    knights(&none, 1);
    let mut same = g.clone();
    pass_pair(&mut same);
    branch(&mut same, Action::ChooseOptional { accept: false });
    assert_eq!(same.state.stack.len(), 2);
    settle(&mut same);
    // The copy takes the only legal target before the original resolves.
    knights(&same, 1);
    assert_eq!(same.object_view(first).zone, Zone::Hand);
    g.move_object(gear, Zone::Battlefield);
    let mut grave = g.clone();
    assert!(grave.counter_stack_item(grave.state.stack[0].id, false));
    grave.move_object(enchantment, Zone::Graveyard);
    pass_pair(&mut grave);
    branch(&mut grave, Action::ChooseOptional { accept: false });
    settle(&mut grave);
    knights(&grave, 1);
    assert_eq!(grave.object_view(first).zone, Zone::Hand);
    grave.grant_graveyard_permission(P0, grave.object_ref(spell), GraveyardCastKind::Cast);
    cast(&mut grave, spell, Some(Target::Card(second)));
    assert_eq!(grave.state.stack.len(), 1);
    settle(&mut grave);
    knights(&grave, 2);
    pass_pair(&mut g);
    for card in [second, third] {
        branch(&mut g, Action::ChooseOptional { accept: true });
        reject(
            &mut g,
            Action::SetStackTarget {
                index: 0,
                target: Target::Card(land),
            },
        );
        branch(
            &mut g,
            Action::SetStackTarget {
                index: 0,
                target: Target::Card(card),
            },
        );
        branch(&mut g, Action::FinishStackTargets);
    }
    assert_eq!(g.state.stack.len(), 3);
    assert!(g.state.stack[1..].iter().all(|item| item.is_copy));
    settle(&mut g);
    for card in [first, second, third] {
        assert_eq!(g.object_view(card).zone, Zone::Hand);
    }
    knights(&g, 3);
    assert_eq!(g.state.players[0].instant_sorcery_cast_this_turn, 1);
}

#[test]
fn chulane_draws_before_optional_land_placement_then_bounces_a_controlled_creature() {
    let mut g = scenario(P0);
    let teller = put(&mut g, P0, "Chulane, Teller of Tales", Zone::Battlefield);
    let rival = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
    let gear = put(&mut g, P0, "Short Bow", Zone::Hand);
    let cub = put(&mut g, P0, "Bear Cub", Zone::Hand);
    let nonland = put(&mut g, P0, "Opt", Zone::Hand);
    let drawn = put(&mut g, P0, "Island", Zone::Library);
    assert_eq!(stats(&g, teller), (2, 4));
    assert!(g.keywords(teller).contains(Keywords::VIGILANCE));
    cast(&mut g, gear, None);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
    cast(&mut g, cub, None);
    pass_pair(&mut g);
    assert_eq!(g.object_view(cub).zone, Zone::Stack);
    assert_eq!(g.object_view(drawn).zone, Zone::Hand);
    assert!(
        g.observe(P1)
            .objects
            .iter()
            .all(|o| o.id != nonland && o.id != drawn)
    );
    let invalid = g.object_ref(nonland);
    reject(&mut g, Action::PutHandLand { object: invalid });
    let mut decline = g.clone();
    branch(&mut decline, Action::DeclineHandEntry);
    settle(&mut decline);
    assert_eq!(decline.object_view(drawn).zone, Zone::Hand);
    let object = g.object_ref(drawn);
    branch(&mut g, Action::PutHandLand { object });
    settle(&mut g);
    assert!(g.on_battlefield(drawn) && !g.object_view(drawn).tapped);
    assert!(!g.state.land_played);
    branch(&mut g, activate(teller, 0));
    assert!(g.legal_actions().contains(&target(teller)));
    reject(&mut g, target(rival));
    reject(&mut g, target(drawn));
    aim(&mut g, Target::Card(cub));
    assert_eq!(g.mana_payment_domain().unwrap().generic, 3);
    pay(&mut g);
    assert!(g.object_view(teller).tapped);
    settle(&mut g);
    assert_eq!(g.object_view(cub).zone, Zone::Hand);
    reject(&mut g, activate(teller, 0));
}
