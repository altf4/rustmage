use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn announce(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
    finish_targets(game);
}

fn finish_targets(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

#[test]
fn tempered_veteran_prices_the_existing_counter_and_unrestricted_routes_differently() {
    let p = Player::P0;
    let mut game = scenario(p);
    let veteran = put(&mut game, p, "Tempered Veteran", Zone::Battlefield);
    let bare = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let grown = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    game.add_counter(grown, CounterKind::PlusOne, 1);
    let mut cheap = game.clone();
    cheap.state.players[p.index()].mana = [1, 0, 0, 0, 0, 0];
    act(&mut cheap, announce(veteran, 0));
    reject(
        &mut cheap,
        Action::ChooseTarget {
            target: Target::Card(bare),
        },
    );
    target(&mut cheap, Target::Card(grown));
    pay(&mut cheap);
    assert!(cheap.object_view(veteran).tapped);
    settle(&mut cheap);
    assert_eq!(cheap.counter_count(grown, CounterKind::PlusOne), 2);

    game.state.players[p.index()].mana = [2, 0, 0, 0, 0, 4];
    act(&mut game, announce(veteran, 1));
    target(&mut game, Target::Card(bare));
    pay(&mut game);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    settle(&mut game);
    assert_eq!(game.counter_count(bare, CounterKind::PlusOne), 1);
}

#[test]
fn the_entity_requires_an_actual_instant_or_sorcery_for_its_mixed_discount() {
    let p = Player::P0;
    let mut game = scenario(p);
    let entity = put(&mut game, p, "Stormwing Entity", Zone::Hand);
    let mut no_prior = game.clone();
    no_prior.state.players[p.index()].mana = [0, 1, 0, 0, 0, 1];
    reject(&mut no_prior, Action::AnnounceCast { card: entity });
    let first = put(&mut game, p, "Shock", Zone::Hand);
    cast(&mut game, first, Some(Target::Player(p.other())));
    settle(&mut game);
    game.state.players[p.index()].mana = [0, 1, 0, 0, 0, 1];
    cast(&mut game, entity, None);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    pass_pair(&mut game);
    pass_pair(&mut game);
    let library = &game.state.players[p.index()].library;
    let looked = [library[library.len() - 1], library[library.len() - 2]];
    for card in looked {
        act(
            &mut game,
            Action::ArrangeLibrary {
                card,
                destination: LibraryDestination::Top,
            },
        );
    }
    assert!(game.keywords(entity).contains(Keywords::FLYING));
    game.state.players[p.index()].mana[3] = 1;
    let next = put(&mut game, p, "Shock", Zone::Hand);
    cast(&mut game, next, Some(Target::Player(p.other())));
    settle(&mut game);
    assert_eq!(stats(&game, entity), (4, 4));
}

#[test]
fn arcanists_colorless_mana_funds_only_instant_and_sorcery_spells() {
    let p = Player::P0;
    let mut game = scenario(p);
    let arcanist = put(&mut game, p, "Vodalian Arcanist", Zone::Battlefield);
    let bear = put(&mut game, p, "Bear Cub", Zone::Hand);
    let negate = put(&mut game, p, "Negate", Zone::Hand);
    game.state.players[p.index()].mana = [0, 0, 0, 0, 1, 0];
    act(
        &mut game,
        Action::ActivateMana {
            card: arcanist,
            ability: 0,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production: [0, 0, 0, 0, 0, 1],
        },
    );
    assert!(game.object_view(arcanist).tapped);
    reject(&mut game, Action::AnnounceCast { card: bear });
    game.state.players[p.index()].mana[1] = 1;
    act(&mut game, Action::Pass);
    let removal = put(&mut game, p.other(), "Shock", Zone::Hand);
    cast(&mut game, removal, Some(Target::Player(p)));
    let stack_id = game.state.stack.last().unwrap().id;
    act(&mut game, Action::Pass);
    cast(&mut game, negate, Some(Target::Stack(stack_id)));
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, STARTING_LIFE);
    assert_eq!(game.object_view(removal).zone, Zone::Graveyard);
}

#[test]
fn masticore_requires_a_discard_and_has_independent_planeswalker_damage_and_protection() {
    let p = Player::P0;
    let mut game = scenario(p);
    let masticore = put(&mut game, p, "Sparkhunter Masticore", Zone::Hand);
    reject(&mut game, Action::AnnounceCast { card: masticore });
    let discard = put(&mut game, p, "Island", Zone::Hand);
    let discarded = game.object_ref(discard);
    act(&mut game, Action::AnnounceCast { card: masticore });
    act(
        &mut game,
        Action::ChooseAdditionalCost { object: discarded },
    );
    pay(&mut game);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    settle(&mut game);
    assert!(
        game.keywords(masticore)
            .contains(Keywords::PROTECTION_PLANESWALKERS)
    );

    let walker = put(
        &mut game,
        p.other(),
        "The Eternal Wanderer",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 3);
    let other = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    act(&mut game, announce(masticore, 0));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    target(&mut game, Target::Card(walker));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 2);
    act(&mut game, announce(masticore, 1));
    pay(&mut game);
    settle(&mut game);
    assert!(game.keywords(masticore).contains(Keywords::INDESTRUCTIBLE));
}

#[test]
fn volcanic_salvo_reduces_only_generic_mana_and_can_deal_six_to_two_permanents() {
    let p = Player::P0;
    let mut game = scenario(p);
    put(&mut game, p, "Serra Angel", Zone::Battlefield);
    put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let first = put(&mut game, p.other(), "Serra Angel", Zone::Battlefield);
    let other = put(
        &mut game,
        p.other(),
        "The Eternal Wanderer",
        Zone::Battlefield,
    );
    game.add_counter(other, CounterKind::Loyalty, 7);
    let spell = put(&mut game, p, "Volcanic Salvo", Zone::Hand);
    game.state.players[p.index()].mana = [0, 0, 0, 1, 0, 4];
    reject(&mut game, Action::AnnounceCast { card: spell });
    game.state.players[p.index()].mana = [0, 0, 0, 2, 0, 3];
    act(&mut game, Action::AnnounceCast { card: spell });
    let mut zero = game.clone();
    finish_targets(&mut zero);
    pay(&mut zero);
    settle(&mut zero);
    assert_eq!(zero.counter_count(other, CounterKind::Loyalty), 7);
    for id in [first, other] {
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    finish_targets(&mut game);
    pay(&mut game);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    settle(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
    assert_eq!(game.counter_count(other, CounterKind::Loyalty), 1);
}

#[test]
fn subira_gives_another_small_creature_evasion_and_installs_a_source_independent_draw() {
    let p = Player::P0;
    let enemy = p.other();
    let mut game = scenario(p);
    let subira = put(
        &mut game,
        p,
        "Subira, Tulzidi Caravanner",
        Zone::Battlefield,
    );
    let small = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let big = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    assert!(game.keywords(subira).contains(Keywords::HASTE));
    act(&mut game, announce(subira, 0));
    for invalid in [subira, big] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(invalid),
            },
        );
    }
    target(&mut game, Target::Card(small));
    pay(&mut game);
    settle(&mut game);
    assert!(game.keywords(small).contains(Keywords::CANT_BE_BLOCKED));

    let discarded = put(&mut game, p, "Shock", Zone::Hand);
    act(&mut game, announce(subira, 1));
    pay(&mut game);
    assert!(game.object_view(subira).tapped);
    assert_eq!(game.object_view(discarded).zone, Zone::Graveyard);
    settle(&mut game);
    game.move_object(subira, Zone::Graveyard);
    game.apply_damage_batch(&[
        DamageEvent {
            source: game.damage_source(small),
            target: Target::Player(enemy),
            amount: 2,
            combat: true,
            preventable: true,
        },
        DamageEvent {
            source: game.damage_source(big),
            target: Target::Player(enemy),
            amount: 3,
            combat: true,
            preventable: true,
        },
    ]);
    assert!(!game.advance_replacements(false));
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 1);
}

#[test]
fn unsubstantiate_returns_a_spell_without_countering_and_can_return_a_creature() {
    let p = Player::P0;
    let other = p.other();
    let mut game = scenario(other);
    let shock = put(&mut game, other, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(p)));
    let pending = game.state.stack.last().unwrap().id;
    act(&mut game, Action::Pass);
    let answer = put(&mut game, p, "Unsubstantiate", Zone::Hand);
    cast(&mut game, answer, Some(Target::Stack(pending)));
    settle(&mut game);
    assert_eq!(game.object_view(shock).zone, Zone::Hand);
    assert_eq!(game.state.players[p.index()].life, STARTING_LIFE);

    let mut game = scenario(p);
    let creature = put(&mut game, other, "Hill Giant", Zone::Battlefield);
    let answer = put(&mut game, p, "Unsubstantiate", Zone::Hand);
    cast(&mut game, answer, Some(Target::Card(creature)));
    settle(&mut game);
    let view = game.object_view(creature);
    assert_eq!((view.zone, view.owner), (Zone::Hand, other));
}

#[test]
fn warden_can_draw_two_from_an_opposing_activated_target() {
    let p = Player::P0;
    let enemy = p.other();
    let mut game = scenario(enemy);
    let warden = put(&mut game, p, "Warden of the Woods", Zone::Battlefield);
    assert!(game.keywords(warden).contains(Keywords::VIGILANCE));
    let dart = put(&mut game, enemy, "Silent Dart", Zone::Battlefield);
    act(&mut game, announce(dart, 0));
    target(&mut game, Target::Card(warden));
    pay(&mut game);
    pass_pair(&mut game);
    for (accept, draws) in [(false, 0), (true, 2)] {
        let mut branch = game.clone();
        act(&mut branch, Action::ChooseOptional { accept });
        settle(&mut branch);
        assert_eq!(branch.state.players[p.index()].cards_drawn_this_turn, draws);
        assert_eq!(branch.object_view(warden).damage, 3);
    }
}

#[test]
fn vito_uses_the_actual_gain_amount_and_binds_lifelink_to_the_current_cohort() {
    let p = Player::P0;
    let enemy = p.other();
    let mut game = scenario(p);
    let vito = put(
        &mut game,
        p,
        "Vito, Thorn of the Dusk Rose",
        Zone::Battlefield,
    );
    let foe = put(&mut game, enemy, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut game, p, "Revitalize", Zone::Hand);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p),
        },
    );
    target(&mut game, Target::Player(enemy));
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, STARTING_LIFE + 3);
    assert_eq!(game.state.players[enemy.index()].life, STARTING_LIFE - 3);

    act(&mut game, announce(vito, 0));
    pay(&mut game);
    settle(&mut game);
    let late = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    assert!(game.keywords(vito).contains(Keywords::LIFELINK));
    assert!(!game.keywords(foe).contains(Keywords::LIFELINK));
    assert!(!game.keywords(late).contains(Keywords::LIFELINK));
}

#[test]
fn trufflesnout_chooses_either_a_counter_on_itself_or_four_life() {
    let p = Player::P0;
    let mut game = scenario(p);
    let boar = put(&mut game, p, "Trufflesnout", Zone::Hand);
    cast(&mut game, boar, None);
    pass_pair(&mut game);
    for (mode, counters, life) in [(0, 1, STARTING_LIFE), (1, 0, STARTING_LIFE + 4)] {
        let mut branch = game.clone();
        act(&mut branch, Action::ChooseMode { mode });
        settle(&mut branch);
        assert_eq!(branch.counter_count(boar, CounterKind::PlusOne), counters);
        assert_eq!(branch.state.players[p.index()].life, life);
    }
}

#[test]
fn waker_applies_a_live_opposing_debuff_and_privately_splits_two_cards_from_hand() {
    let p = Player::P0;
    let mut game = scenario(p);
    let waker = put(&mut game, p, "Waker of Waves", Zone::Hand);
    let own = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let mut battlefield = game.clone();
    battlefield.move_object(waker, Zone::Battlefield);
    assert_eq!(stats(&battlefield, own), (2, 2));
    assert_eq!(stats(&battlefield, foe), (1, 2));
    let first = put(&mut game, p, "Shock", Zone::Library);
    let second = put(&mut game, p, "Opt", Zone::Library);
    act(&mut game, announce(waker, 0));
    pay(&mut game);
    assert_eq!(game.object_view(waker).zone, Zone::Graveyard);
    pass_pair(&mut game);
    assert!(game.observe(p.other()).library_selection.is_none());
    act(&mut game, Action::SelectLibrary { card: first });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    settle(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Hand);
    assert_eq!(game.object_view(second).zone, Zone::Graveyard);
}

#[test]
fn the_enforcer_mills_for_its_own_and_other_rogue_entries_at_flash_timing() {
    let p = Player::P0;
    let opponent = p.other();
    let mut game = scenario(opponent);
    let enforcer = put(&mut game, p, "Thieves' Guild Enforcer", Zone::Hand);
    for _ in 0..6 {
        put(&mut game, opponent, "Forest", Zone::Graveyard);
    }
    act(&mut game, Action::Pass);
    cast(&mut game, enforcer, None);
    settle(&mut game);
    assert_eq!(game.state.players[opponent.index()].library.len(), 6);
    assert_eq!(stats(&game, enforcer), (3, 2));
    assert!(game.keywords(enforcer).contains(Keywords::DEATHTOUCH));
    game.state.active = p;
    game.state.priority = p;
    let rogue = put(&mut game, p, "Merfolk Windrobber", Zone::Hand);
    cast(&mut game, rogue, None);
    settle(&mut game);
    assert_eq!(game.state.players[opponent.index()].library.len(), 4);
}

#[test]
fn kraken_only_chooses_a_target_after_its_draw_payoff_is_paid() {
    let p = Player::P0;
    let mut game = scenario(p);
    put(&mut game, p, "Tolarian Kraken", Zone::Battlefield);
    let creature = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let spell = put(&mut game, p, "Divination", Zone::Hand);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    pass_pair(&mut game);
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineResolutionMana);
    pass_pair(&mut declined);
    act(&mut declined, Action::DeclineResolutionMana);
    settle(&mut declined);
    assert!(!declined.object_view(creature).tapped);

    choose(&mut game, |action| {
        matches!(action, Action::PayResolutionMana { .. })
    });
    target(&mut game, Target::Card(creature));
    pass_pair(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert!(game.object_view(creature).tapped);
    pass_pair(&mut game);
    act(&mut game, Action::DeclineResolutionMana);
    settle(&mut game);
}

#[test]
fn watcher_discounts_own_flying_creatures_and_grows_after_another_flying_creature_enters() {
    let p = Player::P0;
    let mut game = scenario(p);
    let watcher = put(&mut game, p, "Watcher of the Spheres", Zone::Battlefield);
    assert!(game.keywords(watcher).contains(Keywords::FLYING));
    let vehicle = put(&mut game, p, "High-Speed Hoverbike", Zone::Hand);
    game.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
    reject(&mut game, Action::AnnounceCast { card: vehicle });
    let winged = put(&mut game, p, "Faerie Mastermind", Zone::Hand);
    game.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
    cast(&mut game, winged, None);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    settle(&mut game);
    assert_eq!(stats(&game, watcher), (3, 3));
    game.begin_step(Step::End);
    pass_pair(&mut game);
    assert_eq!(stats(&game, watcher), (2, 2));
}
