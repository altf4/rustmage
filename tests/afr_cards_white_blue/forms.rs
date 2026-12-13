use super::*;
use crate::support::{act, cast, put, reject, scenario, settle};
use rustmage::{CounterKind, Keywords, Zone};

#[test]
fn blink_dog_and_guardian_phase_equipment_with_its_host_and_keep_the_original_incarnations() {
    let p = Player::P1;
    let mut root = scenario(p);
    let dog = put(&mut root, p, "Blink Dog", Zone::Battlefield);
    let bear = put(&mut root, p, "Grizzly Bears", Zone::Battlefield);
    let foreign = put(&mut root, p.other(), "Grizzly Bears", Zone::Battlefield);
    let mace = put(&mut root, p, "+2 Mace", Zone::Battlefield);
    let guard = put(&mut root, p, "Guardian of Faith", Zone::Hand);
    equip(&mut root, mace, dog);
    let exact_dog = visible(&root, p, dog).reference;
    let exact_mace = visible(&root, p, mace).reference;
    assert!(
        visible(&root, p, dog)
            .keywords
            .contains(Keywords::DOUBLE_STRIKE)
    );
    let mut self_phase = root.clone();
    act(&mut self_phase, activate(dog, 0));
    finish_announcement(&mut self_phase);
    settle(&mut self_phase);
    assert!(visible(&self_phase, p, dog).phased_out);
    assert!(visible(&self_phase, p, mace).phased_out);
    assert!(!visible(&self_phase, p, bear).phased_out);
    reject(&mut self_phase, activate(dog, 0));
    next_main(&mut self_phase, p.other());
    assert!(visible(&self_phase, p, dog).phased_out);
    next_main(&mut self_phase, p);
    assert!(!visible(&self_phase, p, dog).phased_out);
    assert_eq!(visible(&self_phase, p, dog).reference, exact_dog);
    assert_eq!(visible(&self_phase, p, mace).reference, exact_mace);
    let lands = [0, 1, 2].map(|_| put(&mut root, p, "Plains", Zone::Battlefield));
    next_main(&mut root, p.other());
    act(&mut root, Action::Pass);
    for card in lands {
        act(&mut root, Action::TapMana { card });
    }
    cast(&mut root, guard, None);
    pass_pair(&mut root);
    let mut declined = root.clone();
    act(&mut declined, Action::FinishTargets);
    settle(&mut declined);
    assert!(!visible(&declined, p, dog).phased_out);
    reject(&mut root, target(foreign));
    reject(&mut root, target(guard));
    act(&mut root, target(dog));
    act(&mut root, target(bear));
    if root.legal_actions().contains(&Action::FinishTargets) {
        act(&mut root, Action::FinishTargets);
    }
    settle(&mut root);
    for id in [dog, bear, mace] {
        assert!(visible(&root, p, id).phased_out);
    }
    assert!(!visible(&root, p, guard).phased_out);
    assert!(
        visible(&root, p, guard)
            .keywords
            .contains(Keywords::VIGILANCE)
    );
    next_main(&mut root, p);
    assert_eq!(visible(&root, p, dog).reference, exact_dog);
    assert_eq!(visible(&root, p, mace).reference, exact_mace);
    assert!(!visible(&root, p, mace).phased_out);
}

#[test]
fn true_polymorph_changes_the_color_smite_tests_and_the_copy_survives_an_untap() {
    let p = Player::P0;
    let mut game = scenario(p);
    let victim = put(&mut game, p.other(), "Vampire Nighthawk", Zone::Battlefield);
    let model = put(&mut game, p, "Shivan Dragon", Zone::Battlefield);
    let smite = put(&mut game, p, "Divine Smite", Zone::Hand);
    let change = put(&mut game, p, "True Polymorph", Zone::Hand);
    let bounce = put(&mut game, p, "Unsummon", Zone::Hand);
    let original = visible(&game, p, victim).reference;
    act(&mut game, Action::AnnounceCast { card: smite });
    reject(&mut game, target(model));
    act(&mut game, target(victim));
    finish_announcement(&mut game);
    let mut black = game.clone();
    settle(&mut black);
    assert_eq!(visible(&black, p, victim).zone, Zone::Exile);
    act(&mut game, Action::AnnounceCast { card: change });
    act(&mut game, target(victim));
    reject(&mut game, target(victim));
    act(&mut game, target(model));
    finish_announcement(&mut game);
    let mut stale_model = game.clone();
    cast(&mut stale_model, bounce, Some(Target::Card(model)));
    settle(&mut stale_model);
    assert_eq!(visible(&stale_model, p, victim).zone, Zone::Exile);
    settle(&mut game);
    let phased = visible(&game, p, victim);
    assert_eq!(phased.reference, original);
    assert!(phased.phased_out);
    next_main(&mut game, p.other());
    let returned = visible(&game, p, victim);
    assert!(!returned.phased_out);
    assert_eq!(returned.reference, original);
    assert_eq!(
        (returned.name, returned.power, returned.toughness),
        ("Shivan Dragon", 5, 5)
    );
}

#[test]
fn temporary_dragon_form_keeps_double_strike_and_counts_for_the_disciples_entry_and_ward() {
    let p = Player::P0;
    let mut root = scenario(p);
    let dog = put(&mut root, p, "Blink Dog", Zone::Battlefield);
    let in_hand = put(&mut root, p, "Shivan Dragon", Zone::Hand);
    let disciple = put(&mut root, p, "Dragon's Disciple", Zone::Hand);
    let form = put(&mut root, p, "Mordenkainen's Polymorph", Zone::Hand);
    let shock = put(&mut root, p.other(), "Shock", Zone::Hand);
    let reveal = Action::ChooseEntryBehold {
        object: Some(visible(&root, p, in_hand).reference),
    };
    let no_reveal = Action::ChooseEntryBehold { object: None };
    let mut ordinary = root.clone();
    cast(&mut ordinary, disciple, None);
    pass_pair(&mut ordinary);
    let mut shown = ordinary.clone();
    act(&mut shown, reveal.clone());
    settle(&mut shown);
    assert_eq!(
        visible(&shown, p, disciple)
            .counters
            .get(CounterKind::PlusOne),
        1
    );
    act(&mut ordinary, no_reveal.clone());
    settle(&mut ordinary);
    assert_eq!(
        visible(&ordinary, p, disciple)
            .counters
            .get(CounterKind::PlusOne),
        0
    );
    let initial = visible(&root, p, dog);
    cast(&mut root, form, Some(Target::Card(dog)));
    settle(&mut root);
    let changed = visible(&root, p, dog);
    assert_eq!(
        (changed.power, changed.toughness, changed.colors),
        (4, 4, initial.colors)
    );
    assert!(changed.keywords.contains(Keywords::DOUBLE_STRIKE));
    assert!(changed.keywords.contains(Keywords::FLYING));
    assert!(changed.has_subtype("Dragon"));
    assert!(!changed.has_subtype("Dog"));
    cast(&mut root, disciple, None);
    pass_pair(&mut root);
    assert!(root.legal_actions().contains(&reveal));
    act(&mut root, no_reveal);
    settle(&mut root);
    assert_eq!(
        visible(&root, p, disciple)
            .counters
            .get(CounterKind::PlusOne),
        1
    );
    act(&mut root, Action::Pass);
    cast(&mut root, shock, Some(Target::Card(dog)));
    pass_pair(&mut root);
    let ward = root.observe(p.other()).resolution_payment.unwrap();
    assert_eq!(ward.cost.generic, 1);
    act(&mut root, Action::DeclineResolutionMana);
    settle(&mut root);
    next_main(&mut root, p.other());
    let normal = visible(&root, p, dog);
    assert_eq!(normal.power, initial.power);
    assert!(!normal.keywords.contains(Keywords::FLYING));
    assert!(normal.keywords.contains(Keywords::DOUBLE_STRIKE));
    assert!(normal.has_subtype("Dog"));
}

#[test]
fn ray_of_frost_taps_red_on_entry_but_stops_ordinary_untaps_on_either_color() {
    let p = Player::P1;
    for red in [false, true] {
        let mut game = scenario(p.other());
        let target_creature = put(
            &mut game,
            p.other(),
            if red { "Shivan Dragon" } else { "Blink Dog" },
            Zone::Battlefield,
        );
        let tapper = put(&mut game, p.other(), "Half-Elf Monk", Zone::Battlefield);
        let aura = put(&mut game, p, "Ray of Frost", Zone::Hand);
        act(&mut game, Action::Pass);
        cast(&mut game, aura, Some(Target::Card(target_creature)));
        settle(&mut game);
        let affected = visible(&game, p, target_creature);
        assert_eq!(affected.tapped, red);
        if red {
            assert!(!affected.keywords.contains(Keywords::FLYING));
            reject(&mut game, activate(target_creature, 0));
        } else {
            assert!(affected.keywords.contains(Keywords::DOUBLE_STRIKE));
            if game.actor() != Some(p.other()) {
                act(&mut game, Action::Pass);
            }
            act(&mut game, activate(tapper, 0));
            act(&mut game, target(target_creature));
            finish_announcement(&mut game);
            settle(&mut game);
        }
        next_main(&mut game, p);
        next_main(&mut game, p.other());
        assert!(visible(&game, p, target_creature).tapped);
    }
}

#[test]
fn ray_of_frost_taps_its_former_host_only_if_that_permanent_is_still_red() {
    let p = Player::P0;
    let mut game = scenario(p);
    let dragon = put(&mut game, p.other(), "Shivan Dragon", Zone::Battlefield);
    let blue = put(&mut game, p, "Faerie Vandal", Zone::Battlefield);
    let ray = put(&mut game, p, "Ray of Frost", Zone::Hand);
    let removal = put(&mut game, p, "Disenchant", Zone::Hand);
    let change = put(&mut game, p, "True Polymorph", Zone::Hand);
    let host = visible(&game, p, dragon).reference;
    cast(&mut game, ray, Some(Target::Card(dragon)));
    pass_pair(&mut game);
    assert_eq!(visible(&game, p, ray).attached_to, Some(host));
    cast(&mut game, removal, Some(Target::Card(ray)));
    pass_pair(&mut game);
    assert_eq!(visible(&game, p, ray).zone, Zone::Graveyard);
    assert!(!visible(&game, p, dragon).tapped);
    let saved = game.snapshot();
    settle(&mut game);
    assert!(visible(&game, p, dragon).tapped);

    game.restore(&saved).unwrap();
    act(&mut game, Action::AnnounceCast { card: change });
    act(&mut game, target(dragon));
    act(&mut game, target(blue));
    finish_announcement(&mut game);
    settle(&mut game);
    let changed = visible(&game, p, dragon);
    assert_eq!(changed.reference, host);
    assert_eq!(changed.name, "Faerie Vandal");
    assert!(!changed.tapped);
}
