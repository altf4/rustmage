use super::*;
use crate::support::{act, cast, choose, pay, put, reject, scenario, settle};
use rustmage::{Card, CastCostClause, Keywords, Zone};

#[test]
fn a_dying_dragon_leaves_its_weapon_and_an_animated_sword_stops_discounting_plate_armor() {
    let p = Player::P1;
    let mut root = scenario(p);
    let dragon = put(&mut root, p, "Icingdeath, Frost Tyrant", Zone::Battlefield);
    let sword = put(&mut root, p, "Dancing Sword", Zone::Battlefield);
    let armor = put(&mut root, p, "Plate Armor", Zone::Battlefield);
    let host = put(&mut root, p, "Grizzly Bears", Zone::Battlefield);
    let wearer = put(&mut root, p, "Grizzly Bears", Zone::Battlefield);
    let blocker = put(&mut root, p.other(), "Grizzly Bears", Zone::Battlefield);
    let removal = put(&mut root, p, "Murder", Zone::Hand);
    let bounce = put(&mut root, p.other(), "Unsummon", Zone::Hand);
    equip(&mut root, sword, dragon);
    assert_eq!(
        (
            visible(&root, p, dragon).power,
            visible(&root, p, dragon).toughness
        ),
        (6, 4)
    );
    cast(&mut root, removal, Some(Target::Card(dragon)));
    advance_to(&mut root, &Action::ChooseOptional { accept: true });
    for animate in [false, true] {
        let mut game = root.clone();
        act(&mut game, Action::ChooseOptional { accept: animate });
        settle(&mut game);
        let form = visible(&game, p, sword);
        if animate {
            assert_eq!((form.power, form.toughness), (2, 1));
            assert!(form.keywords.contains(Keywords::FLYING));
            let mut ward = game.clone();
            act(&mut ward, Action::Pass);
            cast(&mut ward, bounce, Some(Target::Card(sword)));
            pass_pair(&mut ward);
            assert_eq!(
                ward.observe(p.other())
                    .resolution_payment
                    .unwrap()
                    .cost
                    .generic,
                1
            );
        }
        let weapon = game
            .observe(p)
            .objects
            .into_iter()
            .find(|o| o.card == Card::from_catalogue_id(8680) && o.zone == Zone::Battlefield)
            .unwrap()
            .id;
        let before = game.observe(p).players[p.index()].mana.iter().sum::<u32>();
        equip(&mut game, armor, wearer);
        let after = game.observe(p).players[p.index()].mana.iter().sum::<u32>();
        assert_eq!(before - after, if animate { 2 } else { 1 });
        assert_eq!(
            (
                visible(&game, p, wearer).power,
                visible(&game, p, wearer).toughness
            ),
            (5, 5)
        );
        let mut ward = game.clone();
        act(&mut ward, Action::Pass);
        cast(&mut ward, bounce, Some(Target::Card(wearer)));
        pass_pair(&mut ward);
        assert_eq!(
            ward.observe(p.other())
                .resolution_payment
                .unwrap()
                .cost
                .generic,
            1
        );
        equip(&mut game, weapon, host);
        assert_eq!(visible(&game, p, host).power, 4);
        attack(&mut game, &[host]);
        reject(&mut game, target(wearer));
        act(&mut game, target(blocker));
        settle(&mut game);
        assert!(visible(&game, p, blocker).tapped);
    }
}

#[test]
fn blackstaff_gives_only_its_current_artifact_a_creature_form_until_the_staff_untaps() {
    let p = Player::P0;
    let mut game = scenario(p);
    let staff = put(
        &mut game,
        p,
        "The Blackstaff of Waterdeep",
        Zone::Battlefield,
    );
    let mace = put(&mut game, p, "+2 Mace", Zone::Battlefield);
    let armor = put(&mut game, p, "Plate Armor", Zone::Battlefield);
    let foreign = put(&mut game, p.other(), "+2 Mace", Zone::Battlefield);
    let conjurer = put(&mut game, p, "Clever Conjurer", Zone::Battlefield);
    let plain = visible(&game, p, mace);
    act(&mut game, activate(staff, 0));
    reject(&mut game, target(staff));
    reject(&mut game, target(foreign));
    act(&mut game, target(mace));
    finish_announcement(&mut game);
    settle(&mut game);
    let creature = visible(&game, p, mace);
    assert_eq!(
        (creature.power, creature.toughness, creature.colors),
        (4, 4, plain.colors)
    );
    assert_eq!(creature.kinds, plain.kinds | 1);
    assert!(visible(&game, p, staff).tapped);
    act(&mut game, activate(conjurer, 0));
    act(&mut game, target(staff));
    finish_announcement(&mut game);
    settle(&mut game);
    assert!(!visible(&game, p, staff).tapped);
    assert_eq!(visible(&game, p, mace).kinds, plain.kinds);
    act(&mut game, activate(staff, 0));
    act(&mut game, target(armor));
    finish_announcement(&mut game);
    settle(&mut game);
    assert_eq!(visible(&game, p, mace).kinds, plain.kinds);
    assert_eq!(visible(&game, p, armor).power, 4);
}

#[test]
fn minimus_containment_turns_a_creature_into_the_only_mana_that_funds_a_pending_spell() {
    let p = Player::P1;
    let mut game = scenario(p);
    let host = put(&mut game, p, "Shivan Dragon", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let land = put(&mut game, p.other(), "Forest", Zone::Battlefield);
    let aura = put(&mut game, p, "Minimus Containment", Zone::Hand);
    let bounce = put(&mut game, p, "Unsummon", Zone::Hand);
    let original = visible(&game, p, host);
    act(&mut game, Action::AnnounceCast { card: aura });
    reject(&mut game, target(land));
    act(&mut game, target(host));
    finish_announcement(&mut game);
    settle(&mut game);
    let changed = visible(&game, p, host);
    assert_eq!(
        (changed.kinds, changed.colors, changed.name),
        (16, original.colors, original.name)
    );
    assert!(!changed.keywords.contains(Keywords::FLYING));
    next_main(&mut game, p.other());
    next_main(&mut game, p);
    assert_eq!(game.observe(p).players[p.index()].mana, [0; 6]);
    act(&mut game, Action::AnnounceCast { card: bounce });
    reject(&mut game, target(host));
    act(&mut game, target(enemy));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    let treasure = Action::TapGrantedMana {
        card: host,
        grantor: visible(&game, p, aura).reference,
        production: [0, 1, 0, 0, 0, 0],
    };
    let checkpoint = game.snapshot();
    let mut indexed = game.clone();
    let at = game
        .legal_actions()
        .iter()
        .position(|a| *a == treasure)
        .unwrap();
    act(&mut game, treasure);
    indexed.apply_index(p, indexed.revision(), at).unwrap();
    assert_eq!(game.snapshot(), indexed.snapshot());
    pay(&mut game);
    settle(&mut game);
    assert_eq!(visible(&game, p, host).zone, Zone::Graveyard);
    assert_eq!(visible(&game, p, aura).zone, Zone::Graveyard);
    assert_eq!(visible(&game, p.other(), enemy).zone, Zone::Hand);
    indexed.restore(&checkpoint).unwrap();
    assert_eq!(visible(&indexed, p, host).zone, Zone::Battlefield);
}

#[test]
fn a_returned_minimus_containment_enchants_hexproof_and_falls_off_a_new_land() {
    let p = Player::P1;
    let mut game = scenario(p);
    let aura = put(&mut game, p, "Minimus Containment", Zone::Graveyard);
    let restoration = put(&mut game, p, "Brilliant Restoration", Zone::Hand);
    let toph = put(&mut game, p, "Toph, the First Metalbender", Zone::Hand);
    let forest = put(&mut game, p, "Forest", Zone::Battlefield);
    let artifact_land = put(&mut game, p, "Scene of the Crime", Zone::Battlefield);

    let mut no_host = game.clone();
    cast(&mut no_host, restoration, None);
    settle(&mut no_host);
    assert_eq!(visible(&no_host, p, aura).zone, Zone::Graveyard);

    let sphinx = put(
        &mut game,
        p.other(),
        "Sphinx of the Final Word",
        Zone::Battlefield,
    );
    let mace = put(&mut game, p, "+2 Mace", Zone::Battlefield);
    let sphinx_ref = visible(&game, p, sphinx).reference;
    let mace_ref = visible(&game, p, mace).reference;
    cast(&mut game, restoration, None);
    pass_pair(&mut game);
    let choices = game.observe(p).aura_entry.unwrap().candidates;
    for id in [forest, artifact_land] {
        let object = visible(&game, p, id).reference;
        assert!(!choices.contains(&object));
        reject(&mut game, Action::ChooseAuraAttachment { object });
    }
    assert!(choices.contains(&sphinx_ref) && choices.contains(&mace_ref));
    let saved = game.snapshot();
    act(
        &mut game,
        Action::ChooseAuraAttachment { object: sphinx_ref },
    );
    settle(&mut game);
    assert_eq!(visible(&game, p, aura).attached_to, Some(sphinx_ref));
    assert!(visible(&game, p, sphinx).has_subtype("Treasure"));
    assert!(
        !visible(&game, p, sphinx)
            .keywords
            .contains(Keywords::HEXPROOF)
    );

    game.restore(&saved).unwrap();
    let attach = Action::ChooseAuraAttachment { object: mace_ref };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &attach)
        .unwrap();
    game.apply_index(p, game.revision(), index).unwrap();
    settle(&mut game);
    assert!(visible(&game, p, mace).has_subtype("Treasure"));
    cast(&mut game, toph, None);
    settle(&mut game);
    assert_eq!(visible(&game, p, aura).zone, Zone::Graveyard);
    let restored = visible(&game, p, mace);
    assert_eq!(restored.kinds, 16 | 2);
    assert!(restored.has_subtype("Equipment"));
    assert!(!restored.has_subtype("Treasure"));
}

#[test]
fn a_circle_blinks_the_exact_hole_returning_its_first_creature_before_the_new_entry_targets() {
    let p = Player::P0;
    let mut game = scenario(p);
    let hole = put(&mut game, p, "Portable Hole", Zone::Hand);
    put(&mut game, p, "Teleportation Circle", Zone::Battlefield);
    let first = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, p.other(), "Goblin Piker", Zone::Battlefield);
    let big = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let land = put(&mut game, p.other(), "Forest", Zone::Battlefield);
    cast(&mut game, hole, None);
    pass_pair(&mut game);
    reject(&mut game, target(big));
    reject(&mut game, target(land));
    act(&mut game, target(first));
    settle(&mut game);
    let old = visible(&game, p, hole).reference;
    assert_eq!(visible(&game, p, first).zone, Zone::Exile);
    advance_to(&mut game, &target(hole));
    let mut skip = game.clone();
    act(&mut skip, Action::FinishTargets);
    settle(&mut skip);
    assert_eq!(visible(&skip, p, first).zone, Zone::Exile);
    act(&mut game, target(hole));
    pass_pair(&mut game);
    assert_ne!(visible(&game, p, hole).reference, old);
    assert_eq!(visible(&game, p, first).zone, Zone::Battlefield);
    act(&mut game, target(second));
    settle(&mut game);
    assert_eq!(visible(&game, p, second).zone, Zone::Exile);
    assert_eq!(visible(&game, p, first).zone, Zone::Battlefield);
}

pub(super) fn cost_clause(game: &mut Game, kind: CastCostClause) {
    let actor = game.actor().unwrap();
    let rows = game.observe(actor).cast_costs.unwrap();
    let index = rows
        .clauses
        .iter()
        .position(|row| row.clause == kind)
        .unwrap();
    act(
        game,
        Action::ChooseCastCost {
            clause: index as u16,
        },
    );
}

#[test]
fn oswald_sacrifices_the_chosen_artifact_as_a_cost_and_searches_for_exactly_one_more() {
    let p = Player::P1;
    let mut game = scenario(p);
    let oswald = put(&mut game, p, "Oswald Fiddlebender", Zone::Battlefield);
    let fuel = put(&mut game, p, "Portable Hole", Zone::Battlefield);
    let foreign = put(&mut game, p.other(), "Portable Hole", Zone::Battlefield);
    let sword = put(&mut game, p, "Dancing Sword", Zone::Library);
    let cheap = put(&mut game, p, "Portable Hole", Zone::Library);
    let creature = put(&mut game, p, "Grizzly Bears", Zone::Library);
    act(&mut game, activate(oswald, 0));
    if game.legal_actions().contains(&Action::BeginOrderedCosts) {
        act(&mut game, Action::BeginOrderedCosts);
        cost_clause(&mut game, CastCostClause::Additional);
    }
    let wrong = Action::ChooseAdditionalCost {
        object: visible(&game, p, foreign).reference,
    };
    reject(&mut game, wrong);
    let sacrifice = Action::ChooseAdditionalCost {
        object: visible(&game, p, fuel).reference,
    };
    act(&mut game, sacrifice);
    for _ in 0..6 {
        if !game.observe(p).stack.is_empty() {
            break;
        }
        choose(&mut game, |a| {
            matches!(a, Action::ChooseCastCost { .. } | Action::PayCosts { .. })
        });
    }
    assert_eq!(visible(&game, p, fuel).zone, Zone::Graveyard);
    assert!(visible(&game, p, oswald).tapped);
    let select = Action::ChooseSearch { card: sword };
    advance_to(&mut game, &select);
    reject(&mut game, Action::ChooseSearch { card: cheap });
    reject(&mut game, Action::ChooseSearch { card: creature });
    let mut miss = game.clone();
    act(&mut miss, Action::FinishSearch);
    settle(&mut miss);
    assert_eq!(visible(&miss, p, fuel).zone, Zone::Graveyard);
    act(&mut game, select);
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    settle(&mut game);
    assert_eq!(visible(&game, p, sword).zone, Zone::Battlefield);
}
