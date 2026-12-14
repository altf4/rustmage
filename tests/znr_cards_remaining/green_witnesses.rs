//! Production-card witnesses for private choices, live costs, and combat restrictions.

use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn additional(game: &Game, card: CardId) -> Action {
    Action::ChooseAdditionalCost {
        object: game.object_ref(card),
    }
}

fn kick(game: &mut Game, card: CardId, kicked: bool) {
    act(game, Action::AnnounceCast { card });
    act(game, Action::ChooseKicker { pay: kicked });
    pay(game);
}

fn advance(game: &mut Game, step: Step) {
    for _ in 0..30 {
        if game.state.step == step {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    panic!("did not reach {step:?}");
}

fn replay(game: &mut Game, action: Action) {
    let actor = game.actor().unwrap();
    let revision = game.revision();
    let before = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|candidate| *candidate == action)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(actor, revision, index).unwrap();
    act(game, action.clone());
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&before).unwrap();
    assert_eq!(
        indexed.apply_index(actor, revision, index),
        Err(Error::StaleRevision)
    );
    act(&mut indexed, action);
    assert_eq!(indexed.snapshot(), game.snapshot());
}

fn life(game: &Game, p: Player) -> i128 {
    game.observe(p).players[p.index()].life
}

fn insect_count(game: &Game, p: Player) -> usize {
    game.observe(p)
        .objects
        .iter()
        .filter(|o| {
            o.is_token()
                && o.zone == Zone::Battlefield
                && o.controller == p
                && o.has_subtype("Insect")
        })
        .count()
}

#[test]
fn swarm_shambler_gets_its_entry_counter_and_only_opposing_spells_trigger_it() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Swarm Shambler", Zone::Hand);
    let own = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let enemy_ability = put(&mut game, p.other(), "Hall Monitor", Zone::Battlefield);
    let enemy_spell = put(&mut game, p.other(), "Shock", Zone::Hand);
    let friendly_spell = put(&mut game, p, "Giant Growth", Zone::Hand);
    cast(&mut game, source, None);
    settle(&mut game);
    assert_eq!(stats(&game, source), (1, 1));
    game.state.objects[source as usize].summoning_sick = false;
    act(&mut game, activate(source, 0));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 2);

    cast(&mut game, friendly_spell, Some(Target::Card(source)));
    settle(&mut game);
    assert_eq!(insect_count(&game, p), 0);
    act(&mut game, Action::Pass);
    act(&mut game, activate(enemy_ability, 0));
    act(&mut game, target(source));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(insect_count(&game, p), 0);

    if game.actor() != Some(p.other()) {
        act(&mut game, Action::Pass);
    }
    let mut unmarked = game.clone();
    cast(&mut unmarked, enemy_spell, Some(Target::Card(own)));
    settle(&mut unmarked);
    assert_eq!(insect_count(&unmarked, p), 0);
    cast(&mut game, enemy_spell, Some(Target::Card(source)));
    settle(&mut game);
    assert_eq!(insect_count(&game, p), 1);
}

#[test]
fn tajuru_paragon_has_its_five_types_and_reveals_an_exact_kicked_window() {
    let p = Player::P1;
    let mut game = scenario(p);
    let paragon = put(&mut game, p, "Tajuru Paragon", Zone::Hand);
    for ty in ["Elf", "Cleric", "Rogue", "Warrior", "Wizard"] {
        assert!(game.has_subtype(paragon, ty));
    }
    let below = put(&mut game, p, "Expedition Champion", Zone::Library);
    let hit = put(&mut game, p, "Grotag Night-Runner", Zone::Library);
    let miss = put(&mut game, p, "Bear Cub", Zone::Library);
    for _ in 0..4 {
        put(&mut game, p, "Forest", Zone::Library);
    }

    let mut unkicked = game.clone();
    kick(&mut unkicked, paragon, false);
    settle(&mut unkicked);
    assert_eq!(unkicked.object_view(hit).zone, Zone::Library);

    kick(&mut game, paragon, true);
    pass_pair(&mut game);
    game.move_object(paragon, Zone::Graveyard);
    pass_pair(&mut game);
    let public = game.observe(p.other()).library_selection.unwrap();
    assert_eq!(public.remaining.len(), 6);
    assert!(public.remaining.iter().any(|object| object.id == miss));
    reject(&mut game, Action::SelectLibrary { card: miss });
    reject(&mut game, Action::SelectLibrary { card: below });
    replay(&mut game, Action::SelectLibrary { card: hit });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    assert_eq!(game.object_view(hit).zone, Zone::Hand);
    assert_eq!(game.state.players[p.index()].library.last(), Some(&below));
}

#[test]
fn kicked_taunting_arbormage_restricts_every_eligible_blocker() {
    let p = Player::P0;
    let mut game = scenario(p);
    let creature = put(&mut game, p, "Taunting Arbormage", Zone::Hand);
    let attacker = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let other = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let blockers = ["Bear Cub", "Hill Giant", "Bear Cub"]
        .map(|name| put(&mut game, p.other(), name, Zone::Battlefield));
    game.state.objects[blockers[2] as usize].tapped = true;
    kick(&mut game, creature, true);
    pass_pair(&mut game);
    act(&mut game, target(attacker));
    settle(&mut game);
    advance(&mut game, Step::Attackers);
    for card in [attacker, other] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    advance(&mut game, Step::Blockers);
    reject(&mut game, Action::FinishBlockers);
    reject(
        &mut game,
        Action::Block {
            attacker: other,
            blocker: blockers[0],
        },
    );
    reject(
        &mut game,
        Action::Block {
            attacker,
            blocker: blockers[2],
        },
    );
    for blocker in blockers[..2].iter().copied() {
        act(&mut game, Action::Block { attacker, blocker });
    }
    act(&mut game, Action::FinishBlockers);
    assert!(game.permanent_blocked_this_turn(game.object_ref(blockers[0])));
    assert!(game.permanent_blocked_this_turn(game.object_ref(blockers[1])));
    assert!(!game.permanent_blocked_this_turn(game.object_ref(blockers[2])));
}

#[test]
fn turntimber_symbiosis_is_private_and_uses_preentry_mana_value_for_its_counters() {
    let p = Player::P0;
    let mut game = scenario(p);
    let spell = put(
        &mut game,
        p,
        "Turntimber Symbiosis // Turntimber, Serpentine Wood",
        Zone::Hand,
    );
    let eighth = put(&mut game, p, "Bear Cub", Zone::Library);
    let cheap = put(&mut game, p, "Expedition Champion", Zone::Library);
    let expensive = put(&mut game, p, "Hill Giant", Zone::Library);
    let noncreature = put(&mut game, p, "Opt", Zone::Library);
    for _ in 0..4 {
        put(&mut game, p, "Forest", Zone::Library);
    }
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    assert_eq!(
        game.observe(p).library_selection.unwrap().remaining.len(),
        7
    );
    assert!(
        game.observe(p.other())
            .library_selection
            .is_none_or(|view| view.remaining.is_empty())
    );
    reject(&mut game, Action::SelectLibrary { card: eighth });
    reject(&mut game, Action::SelectLibrary { card: noncreature });
    for (selected, amount) in [(cheap, 3), (expensive, 0)] {
        let mut branch = game.clone();
        replay(&mut branch, Action::SelectLibrary { card: selected });
        if branch
            .legal_actions()
            .contains(&Action::FinishLibrarySelection)
        {
            act(&mut branch, Action::FinishLibrarySelection);
        }
        assert!(branch.on_battlefield(selected));
        assert_eq!(branch.counter_count(selected, CounterKind::PlusOne), amount);
        assert_eq!(
            branch.state.players[p.index()].library.last(),
            Some(&eighth)
        );
    }
}

#[test]
fn turntimber_wood_can_enter_untapped_for_life_and_produces_green() {
    let p = Player::P1;
    for pay_life in [false, true] {
        let mut game = scenario(p);
        let land = put(
            &mut game,
            p,
            "Turntimber Symbiosis // Turntimber, Serpentine Wood",
            Zone::Hand,
        );
        act(&mut game, Action::PlayLandBack { card: land });
        replay(&mut game, Action::ChooseEntryLife { pay: pay_life });
        assert_eq!(game.object_view(land).name, "Turntimber, Serpentine Wood");
        assert_eq!(game.object_view(land).tapped, !pay_life);
        assert_eq!(life(&game, p), STARTING_LIFE - if pay_life { 3 } else { 0 });
        if pay_life {
            game.state.players[p.index()].mana = [0; 6];
            choose(
                &mut game,
                |a| matches!(a, Action::ActivateMana { card, production, .. } if *card == land && *production == [0, 0, 0, 0, 1, 0]),
            );
            assert_eq!(game.state.players[p.index()].mana, [0, 0, 0, 0, 1, 0]);
        }
    }
}

#[test]
fn vastwood_surge_finds_tapped_basics_and_only_its_paid_kicker_grows_current_creatures() {
    let p = Player::P0;
    for kicked in [false, true] {
        let mut game = scenario(p);
        let spell = put(&mut game, p, "Vastwood Surge", Zone::Hand);
        let own = put(&mut game, p, "Bear Cub", Zone::Battlefield);
        let foe = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
        let first = put(&mut game, p, "Island", Zone::Library);
        let second = put(&mut game, p, "Plains", Zone::Library);
        let nonbasic = put(&mut game, p, "Battlefield Forge", Zone::Library);
        kick(&mut game, spell, kicked);
        pass_pair(&mut game);
        reject(&mut game, Action::ChooseSearch { card: nonbasic });
        for card in [first, second] {
            act(&mut game, Action::ChooseSearch { card });
        }
        if game.legal_actions().contains(&Action::FinishSearch) {
            act(&mut game, Action::FinishSearch);
        }
        for card in [first, second] {
            assert!(game.on_battlefield(card) && game.object_view(card).tapped);
        }
        assert_eq!(game.counter_count(foe, CounterKind::PlusOne), 0);
        assert_eq!(
            game.counter_count(own, CounterKind::PlusOne),
            if kicked { 2 } else { 0 }
        );
    }
}

#[test]
fn vine_gecko_discounts_only_the_first_kicked_spell_but_triggers_for_both() {
    let p = Player::P1;
    let mut game = scenario(p);
    let gecko = put(&mut game, p, "Vine Gecko", Zone::Battlefield);
    for (generic, placed) in [(5, 1), (6, 2)] {
        let spell = put(&mut game, p, "Roil Eruption", Zone::Hand);
        game.state.players[p.index()].mana = [0, 0, 0, 1, 0, 8];
        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, Action::ChooseKicker { pay: true });
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(p.other()),
            },
        );
        assert_eq!(game.mana_payment_domain().unwrap().generic, generic);
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.counter_count(gecko, CounterKind::PlusOne), placed);
    }
}

#[test]
fn moss_pit_skeleton_uses_paid_entry_and_recurs_after_even_an_opponents_counter_effect() {
    let p = Player::P0;
    let mut paid = scenario(p);
    let skeleton = put(&mut paid, p, "Moss-Pit Skeleton", Zone::Hand);
    kick(&mut paid, skeleton, true);
    settle(&mut paid);
    assert_eq!(stats(&paid, skeleton), (5, 5));

    let mut game = scenario(p.other());
    let skeleton = put(&mut game, p, "Moss-Pit Skeleton", Zone::Graveyard);
    let ally = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let maker = put(&mut game, p.other(), "Dauntless Survivor", Zone::Hand);
    cast(&mut game, maker, None);
    pass_pair(&mut game);
    act(&mut game, target(ally));
    pass_pair(&mut game);

    let mut gone = game.clone();
    gone.move_object(skeleton, Zone::Exile);
    gone.move_object(skeleton, Zone::Graveyard);
    settle(&mut gone);
    assert_eq!(gone.object_view(skeleton).zone, Zone::Graveyard);
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(decline.object_view(skeleton).zone, Zone::Graveyard);
    replay(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(
        game.state.players[p.index()].library.last(),
        Some(&skeleton)
    );
}

#[test]
fn nissa_uses_landfall_loyalty_and_lets_you_decline_just_the_animation() {
    let p = Player::P1;
    let mut game = scenario(p);
    let nissa = put(&mut game, p, "Nissa of Shadowed Boughs", Zone::Hand);
    let land = put(&mut game, p, "Forest", Zone::Hand);
    let foreign = put(&mut game, p.other(), "Forest", Zone::Battlefield);
    cast(&mut game, nissa, None);
    settle(&mut game);
    assert_eq!(game.counter_count(nissa, CounterKind::Loyalty), 4);
    act(&mut game, Action::PlayLand { card: land });
    settle(&mut game);
    assert_eq!(game.counter_count(nissa, CounterKind::Loyalty), 5);
    game.state.objects[land as usize].tapped = true;
    act(&mut game, activate(nissa, 0));
    reject(&mut game, target(foreign));
    act(&mut game, target(land));
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    pass_pair(&mut game);
    assert!(!game.object_view(land).tapped);
    assert_eq!(game.counter_count(nissa, CounterKind::Loyalty), 6);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(decline.object_view(land).kinds & 3, 2);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.object_view(land).kinds & 3, 3);
    assert!(game.has_subtype(land, "Forest") && game.has_subtype(land, "Elemental"));
    assert_eq!(stats(&game, land), (3, 3));
    assert!(
        game.keywords(land)
            .contains(Keywords::HASTE.union(Keywords::MENACE))
    );
}

#[test]
fn nissa_deploys_from_either_zone_at_the_live_cutoff_with_two_entry_counters() {
    let p = Player::P0;
    let mut game = scenario(p);
    let nissa = put(&mut game, p, "Nissa of Shadowed Boughs", Zone::Battlefield);
    game.add_counter(nissa, CounterKind::Loyalty, 6);
    let removed = put(&mut game, p, "Forest", Zone::Battlefield);
    for _ in 0..2 {
        put(&mut game, p, "Forest", Zone::Battlefield);
    }
    let hand = put(&mut game, p, "Bear Cub", Zone::Hand);
    let graveyard = put(&mut game, p, "Bear Cub", Zone::Graveyard);
    let expensive = put(&mut game, p, "Expedition Champion", Zone::Hand);
    act(&mut game, activate(nissa, 1));
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert_eq!(game.counter_count(nissa, CounterKind::Loyalty), 1);
    game.move_object(removed, Zone::Graveyard);
    pass_pair(&mut game);
    assert_eq!(
        game.observe(p.other()).effect_choice.unwrap().candidates,
        [game.object_ref(graveyard)]
    );
    let illegal = Action::ChooseEffectObject {
        object: game.object_ref(expensive),
    };
    reject(&mut game, illegal);
    for card in [hand, graveyard] {
        let mut chosen = game.clone();
        let action = Action::ChooseEffectObject {
            object: chosen.object_ref(card),
        };
        replay(&mut chosen, action);
        assert!(chosen.on_battlefield(card));
        assert_eq!(chosen.counter_count(card, CounterKind::PlusOne), 2);
    }
}

#[test]
fn yasharn_pairs_one_basic_of_each_subtype_and_stops_nonland_sacrifice_casts() {
    let p = Player::P1;
    let mut game = scenario(p);
    let yasharn = put(&mut game, p, "Yasharn, Implacable Earth", Zone::Hand);
    let forest = put(&mut game, p, "Forest", Zone::Library);
    let second = put(&mut game, p, "Forest", Zone::Library);
    let plains = put(&mut game, p, "Plains", Zone::Library);
    let wrong = put(&mut game, p, "Island", Zone::Library);
    let spell = put(&mut game, p, "Village Rites", Zone::Hand);
    put(&mut game, p, "Bear Cub", Zone::Battlefield);
    cast(&mut game, yasharn, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    reject(&mut game, Action::ChooseSearch { card: wrong });
    act(&mut game, Action::ChooseSearch { card: forest });
    reject(&mut game, Action::ChooseSearch { card: second });
    act(&mut game, Action::ChooseSearch { card: plains });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    for card in [forest, plains] {
        assert_eq!(game.object_view(card).zone, Zone::Hand);
    }
    reject(&mut game, Action::AnnounceCast { card: spell });
    game.move_object(yasharn, Zone::Graveyard);
    act(&mut game, Action::AnnounceCast { card: spell });
}

#[test]
fn relic_amulet_accepts_zero_and_deals_from_its_committed_charge_receipt() {
    let p = Player::P0;
    for count in [0, 2] {
        let mut game = scenario(p);
        let amulet = put(&mut game, p, "Relic Amulet", Zone::Battlefield);
        let victim = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
        if count > 0 {
            let shock = put(&mut game, p, "Shock", Zone::Hand);
            cast(&mut game, shock, Some(Target::Player(p.other())));
            settle(&mut game);
            let wizard = put(&mut game, p, "Magmatic Channeler", Zone::Hand);
            cast(&mut game, wizard, None);
            settle(&mut game);
        }
        assert_eq!(game.counter_count(amulet, CounterKind::Charge), count);
        game.add_counter(amulet, CounterKind::Quest, 1);
        game.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
        act(&mut game, activate(amulet, 0));
        act(&mut game, target(victim));
        replay(
            &mut game,
            Action::PayCosts {
                payment: [0, 0, 0, 0, 0, 2],
            },
        );
        assert_eq!(game.counter_count(amulet, CounterKind::Charge), 0);
        assert_eq!(game.counter_count(amulet, CounterKind::Quest), 1);
        game.add_counter(amulet, CounterKind::Charge, 3);
        settle(&mut game);
        assert_eq!(game.object_view(victim).damage, i128::from(count));
    }
}

#[test]
fn relic_golem_uses_only_the_opponents_live_graveyard_for_attacking_or_blocking() {
    let p = Player::P1;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Relic Golem", Zone::Battlefield);
    let mut last = 0;
    for _ in 0..7 {
        last = put(&mut game, p.other(), "Forest", Zone::Graveyard);
    }
    for _ in 0..8 {
        put(&mut game, p, "Forest", Zone::Graveyard);
    }
    let mut before = game.clone();
    advance(&mut before, Step::Attackers);
    reject(&mut before, Action::Attack { card: source });

    let library = &game.state.players[p.other().index()].library;
    let library_size = library.len();
    let milled = *library.last().unwrap();
    act(&mut game, activate(source, 0));
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(
        game.state.players[p.other().index()].library.len(),
        library_size - 2
    );
    game.state.objects[source as usize].tapped = false;
    let mut eighth = game.clone();
    advance(&mut eighth, Step::Attackers);
    act(&mut eighth, Action::Attack { card: source });
    for card in [last, milled] {
        game.move_object(card, Zone::Exile);
    }
    advance(&mut game, Step::Attackers);
    reject(&mut game, Action::Attack { card: source });

    let mut defending = scenario(p.other());
    let source = put(&mut defending, p, "Relic Golem", Zone::Battlefield);
    let attacker = put(&mut defending, p.other(), "Bear Cub", Zone::Battlefield);
    for _ in 0..7 {
        put(&mut defending, p.other(), "Forest", Zone::Graveyard);
    }
    advance(&mut defending, Step::Attackers);
    act(&mut defending, Action::Attack { card: attacker });
    act(&mut defending, Action::FinishAttackers);
    advance(&mut defending, Step::Blockers);
    let block = Action::Block {
        attacker,
        blocker: source,
    };
    reject(&mut defending, block.clone());
    put(&mut defending, p.other(), "Forest", Zone::Graveyard);
    act(&mut defending, block);
}

#[test]
fn relic_vial_sees_its_last_cleric_die_when_it_pays_the_activation_cost() {
    let p = Player::P0;
    let mut game = scenario(p);
    let vial = put(&mut game, p, "Relic Vial", Zone::Battlefield);
    let cleric = put(&mut game, p, "Marauding Blight-Priest", Zone::Battlefield);
    let other = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let foreign = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    act(&mut game, activate(vial, 0));
    let invalid = additional(&game, foreign);
    reject(&mut game, invalid);
    let cost = additional(&game, cleric);
    act(&mut game, cost);
    pay(&mut game);
    assert_eq!(game.object_view(cleric).zone, Zone::Graveyard);
    assert!(game.object_view(vial).tapped);
    settle(&mut game);
    assert_eq!(life(&game, p.other()), STARTING_LIFE - 1);
    assert_eq!(life(&game, p), STARTING_LIFE + 1);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 1);
    game.move_object(other, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(life(&game, p.other()), STARTING_LIFE - 1);
}
