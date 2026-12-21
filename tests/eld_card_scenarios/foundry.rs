//! Mana abilities, Food payments, sacrifice triggers, spell copies and name choices.
use crate::{common::*, iko_mana::assert_colors};

fn mana(id: CardId, cost: u32, production: Mana) -> Action {
    Action::ActivateMana {
        card: id,
        ability: 0,
        payment: [0, 0, 0, 0, 0, cost],
        counter_payment: Counters::default(),
        production,
    }
}

#[test]
fn egg_draws_and_can_be_eaten_or_sacrificed_to_filter_during_a_cast() {
    let mut g = scenario(P0);
    let id = put(&mut g, P0, "Golden Egg", Zone::Hand);
    let top = put(&mut g, P0, "Island", Zone::Library);
    cast(&mut g, id, None);
    settle(&mut g);
    assert_eq!(g.object_view(top).zone, Zone::Hand);
    assert!(g.has_subtype(id, "Food"));
    let mut eaten = g.clone();
    eaten.state.players[0].mana = [0, 0, 0, 0, 0, 2];
    act(&mut eaten, activate(id, 1));
    pay(&mut eaten);
    assert_eq!(eaten.object_view(id).zone, Zone::Graveyard);
    assert_eq!(life(&eaten), [20, 20]);
    settle(&mut eaten);
    assert_eq!(life(&eaten), [23, 20]);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 1];
    reject(&mut g, activate(id, 1));
    for i in 0..6 {
        let mut child = g.clone();
        let mut one = [0; 6];
        one[i] = 1;
        if i == 5 {
            reject(&mut child, mana(id, 1, one));
            continue;
        }
        branch(&mut child, mana(id, 1, one));
        assert_eq!(child.object_view(id).zone, Zone::Graveyard);
        assert_eq!(child.state.players[0].mana, one);
        assert!(child.state.stack.is_empty());
    }
    let shock = put(&mut g, P0, "Shock", Zone::Hand);
    branch(&mut g, Action::AnnounceCast { card: shock });
    aim(&mut g, Target::Player(P1));
    let red = [0, 0, 0, 1, 0, 0];
    let options = rustmage::AutoTapOptions::default();
    let attempt = g.attempt_view(P0).unwrap().attempt_id;
    let root = g.snapshot();
    let revision = g.revision();
    let suggestion = g.auto_pay_mana(P0, revision, attempt, &options).unwrap();
    assert!(suggestion.actions.is_empty() && suggestion.payment.is_none());
    assert_eq!(g.snapshot(), root);
    assert_eq!(g.revision(), revision);
    // Whether to sacrifice the Food for mana belongs to the player.
    branch(&mut g, mana(id, 1, red));
    let mut assisted = g.clone();
    let result = assisted
        .auto_pay_mana(P0, g.revision(), attempt, &options)
        .unwrap();
    assert_eq!(result.actions, [Action::PayCosts { payment: red }]);
    branch(&mut g, Action::PayCosts { payment: red });
    assert_eq!(g.snapshot(), assisted.snapshot());
    settle(&mut g);
    assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    assert_eq!(life(&g), [20, 18]);
}

#[test]
fn scarecrow_filters_two_for_one_without_tapping_and_the_wheel_must_choose() {
    let mut g = scenario(P0);
    let source = put(&mut g, P0, "Signpost Scarecrow", Zone::Hand);
    cast(&mut g, source, None);
    settle(&mut g);
    assert_eq!(stats(&g, source), (2, 4));
    assert!(g.keywords(source).contains(Keywords::VIGILANCE));
    g.state.players[0].mana = [0, 0, 0, 0, 0, 4];
    for i in 0..6 {
        let mut child = g.clone();
        let mut one = [0; 6];
        one[i] = 1;
        if i == 5 {
            reject(&mut child, mana(source, 2, one));
            continue;
        }
        reject(&mut child, mana(source, 1, one));
        for _ in 0..2 {
            branch(&mut child, mana(source, 2, one));
        }
        one[i] = 2;
        assert_eq!(child.state.players[0].mana, one);
        assert!(!child.object_view(source).tapped);
    }
    let wheel = put(&mut g, P0, "Spinning Wheel", Zone::Battlefield);
    assert_colors(&mut g, wheel, &[0, 1, 2, 3, 4]);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 4];
    reject(&mut g, activate(wheel, 1));
    g.state.players[0].mana[5] = 5;
    act(&mut g, activate(wheel, 1));
    reject(&mut g, target(wheel));
    aim(&mut g, Target::Card(source));
    reject(&mut g, mana(wheel, 0, [0, 0, 0, 1, 0, 0]));
    pay(&mut g);
    assert!(g.object_view(wheel).tapped);
    assert!(!g.object_view(source).tapped);
    settle(&mut g);
    assert!(g.object_view(source).tapped);
}

#[test]
fn banner_buffs_only_friendly_creatures_in_the_color_it_produces() {
    let mut g = scenario(P0);
    let red = put(&mut g, P0, "Seven Dwarves", Zone::Battlefield);
    let mixed = put(&mut g, P0, "Inspiring Veteran", Zone::Battlefield);
    let nor = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, P1, "Seven Dwarves", Zone::Battlefield);
    let banner = put(&mut g, P0, "Heraldic Banner", Zone::Hand);
    cast(&mut g, banner, None);
    pass_pair(&mut g);
    branch(
        &mut g,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::Color(ChoiceColor::Red),
        },
    );
    settle(&mut g);
    for (id, expected) in [
        (red, (3, 2)),
        (mixed, (3, 2)),
        (nor, (2, 2)),
        (enemy, (2, 2)),
    ] {
        assert_eq!(stats(&g, id), expected);
    }
    assert_colors(&mut g, banner, &[3]);
    g.move_object(banner, Zone::Hand);
    assert_eq!(stats(&g, red), (2, 2));
}

#[test]
fn spyglass_sees_the_hand_and_disables_both_castles_but_leaves_their_mana() {
    let mut g = scenario(P0);
    let one = put(&mut g, P0, "Castle Ardenvale", Zone::Battlefield);
    let other = put(&mut g, P1, "Castle Ardenvale", Zone::Battlefield);
    let secret = put(&mut g, P1, "Jousting Dummy", Zone::Hand);
    let glass = put(&mut g, P0, "Sorcerous Spyglass", Zone::Hand);
    assert!(g.legal_actions().contains(&activate(one, 1)));
    cast(&mut g, glass, None);
    pass_pair(&mut g);
    let seen = g.observe(P0).entry_value.unwrap().opponent_hand.unwrap();
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].id, secret);
    assert!(g.observe(P1).entry_value.unwrap().opponent_hand.is_none());
    let value =
        EntryChoiceValue::CardName(rustmage_core::CardName::from_name("Castle Ardenvale").unwrap());
    branch(&mut g, Action::ChooseEntryValue { value });
    settle(&mut g);
    reject(&mut g, activate(one, 1));
    assert!(g.named_activation_prohibited(other));
    assert_colors(&mut g, one, &[0]);
    g.move_object(glass, Zone::Graveyard);
    assert!(!g.named_activation_prohibited(other));
}

#[test]
fn oven_checks_last_toughness_and_bakes_one_or_two_food_in_one_batch() {
    for (bonus, expected) in [(1, 1), (2, 2)] {
        let mut g = scenario(P0);
        let oven = put(&mut g, P0, "Witch's Oven", Zone::Battlefield);
        let payee = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
        let opponent = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
        g.add_counter(payee, CounterKind::PlusOne, bonus);
        branch(&mut g, activate(oven, 0));
        for id in [oven, opponent] {
            let object = g.object_ref(id);
            reject(&mut g, Action::ChooseAdditionalCost { object });
        }
        additional(&mut g, &[payee]);
        assert!(g.object_view(oven).tapped);
        assert_eq!(g.object_view(payee).zone, Zone::Graveyard);
        assert!(tokens(&g, P0).is_empty());
        g.move_object(payee, Zone::Battlefield);
        assert_eq!(stats(&g, payee), (2, 2));
        settle(&mut g);
        let foods = tokens(&g, P0);
        assert_eq!(foods.len(), expected);
        assert!(
            foods
                .iter()
                .all(|t| t.has_subtype("Food") && t.card.is_artifact())
        );
    }
}

#[test]
fn familiar_eats_its_own_food_and_drains_again_after_the_oven() {
    let mut g = scenario(P0);
    let oven = put(&mut g, P0, "Witch's Oven", Zone::Battlefield);
    let cat = put(&mut g, P0, "Cauldron Familiar", Zone::Hand);
    cast(&mut g, cat, None);
    settle(&mut g);
    assert_eq!(life(&g), [21, 19]);
    let original = g.object_ref(cat);
    act(&mut g, activate(oven, 0));
    additional(&mut g, &[cat]);
    reject(&mut g, activate(cat, 0));
    settle(&mut g);
    let food = tokens(&g, P0)[0].id;
    act(&mut g, activate(cat, 0));
    additional(&mut g, &[food]);
    assert!(!g.on_battlefield(food));
    assert_eq!(g.object_view(cat).zone, Zone::Graveyard);
    settle(&mut g);
    assert!(g.on_battlefield(cat));
    assert_ne!(g.object_ref(cat), original);
    assert_eq!(life(&g), [22, 18]);
}

#[test]
fn broom_copies_itself_after_a_paid_sacrifice_even_if_the_source_left() {
    let mut g = scenario(P0);
    let broom = put(&mut g, P0, "Sorcerer's Broom", Zone::Battlefield);
    let food = put(&mut g, P0, "Gingerbrute", Zone::Battlefield);
    let gone = put(&mut g, P0, "Gingerbrute", Zone::Battlefield);
    g.move_object(gone, Zone::Graveyard);
    g.prepare_triggers();
    assert!(g.state.stack.is_empty());
    let oven = put(&mut g, P0, "Witch's Oven", Zone::Battlefield);
    let mut itself = g.clone();
    act(&mut itself, activate(oven, 0));
    additional(&mut itself, &[broom]);
    assert_eq!(itself.state.stack.len(), 1);
    act(&mut g, activate(food, 1));
    pay(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    assert_eq!(g.object_view(food).zone, Zone::Graveyard);
    g.move_object(broom, Zone::Graveyard);
    pass_pair(&mut g);
    let mut decline = g.clone();
    branch(&mut decline, Action::DeclineResolutionMana);
    settle(&mut decline);
    assert!(tokens(&decline, P0).is_empty());
    reject(&mut g, Action::PayResolutionMana { payment: [0; 6] });
    branch(
        &mut g,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 3],
        },
    );
    settle(&mut g);
    let copies = tokens(&g, P0);
    assert_eq!(copies.len(), 1);
    assert_eq!(copies[0].name(), "Sorcerer's Broom");
    assert_eq!((copies[0].power, copies[0].toughness), (2, 1));
    assert_eq!(life(&g), [23, 20]);
    let second = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    act(&mut g, activate(oven, 0));
    additional(&mut g, &[second]);
    assert_eq!(g.state.stack.len(), 2);
}

#[test]
fn clover_retargets_one_copy_but_only_the_original_can_go_on_an_adventure() {
    let mut g = scenario(P0);
    put(&mut g, P0, "Lucky Clover", Zone::Battlefield);
    let first = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
    let other = put(&mut g, P1, "Gingerbrute", Zone::Battlefield);
    let giant = put(&mut g, P0, "Bonecrusher Giant", Zone::Hand);
    adventure(&mut g, giant, Some(Target::Card(first)));
    assert_eq!(g.state.stack.len(), 2);
    pass_pair(&mut g);
    let copy = g.observe(P0).retarget.unwrap().item;
    assert!(copy.is_copy);
    assert_eq!(copy.cast.unwrap().face, CastFace::Adventure);
    let mut same = g.clone();
    branch(&mut same, Action::FinishStackTargets);
    settle(&mut same);
    assert_eq!(same.object_view(first).zone, Zone::Graveyard);
    assert_eq!(same.object_view(giant).zone, Zone::Graveyard);
    assert!(same.observe(P0).adventures.is_empty());
    branch(
        &mut g,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(other),
        },
    );
    act(&mut g, Action::FinishStackTargets);
    assert_eq!(g.state.stack.len(), 2);
    settle(&mut g);
    for id in [first, other] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    assert_eq!(g.observe(P0).adventures.len(), 1);
    assert_eq!(g.object_view(giant).zone, Zone::Exile);
    reject(&mut g, Action::AnnounceAdventure { card: giant });
    act(&mut g, Action::AnnounceExile { card: giant });
    pay(&mut g);
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    assert!(g.on_battlefield(giant));
    assert!(g.observe(P0).adventures.is_empty());
}

#[test]
fn both_clovers_copy_a_targetless_adventure_without_new_play_permissions() {
    let mut g = scenario(P0);
    for seat in [P0, P0, P1] {
        put(&mut g, seat, "Lucky Clover", Zone::Battlefield);
    }
    let pair = put(&mut g, P0, "Curious Pair", Zone::Hand);
    adventure(&mut g, pair, None);
    order(&mut g);
    assert_eq!(g.state.stack.len(), 3);
    for count in 1..=2 {
        pass_pair(&mut g);
        assert!(g.state.stack.last().unwrap().is_copy);
        branch(&mut g, Action::Pass);
        branch(&mut g, Action::Pass);
        assert_eq!(tokens(&g, P0).len(), count);
        assert_eq!(g.object_view(pair).zone, Zone::Stack);
        for viewer in [P0, P1] {
            assert!(g.observe(viewer).adventures.is_empty());
        }
    }
    settle(&mut g);
    let food = tokens(&g, P0);
    assert_eq!(food.len(), 3);
    assert!(
        food.iter()
            .all(|o| o.name() == "Food Token" && o.has_subtype("Food"))
    );
    assert!(tokens(&g, P1).is_empty());
    for viewer in [P0, P1] {
        let rights = g.observe(viewer).adventures;
        assert_eq!(rights.len(), 1);
        assert_eq!(rights[0].object, g.object_ref(pair));
        assert_eq!(rights[0].player, P0);
    }
    recast(&mut g, pair);
    assert!(g.observe(P0).adventures.is_empty());
    assert_eq!(tokens(&g, P0).len(), 3);
}
