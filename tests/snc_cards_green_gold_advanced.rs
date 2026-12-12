//! Actual-card acceptance for Street of New Capenna collector numbers 166–190.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn target(choice: Target) -> Action {
    Action::ChooseTarget { target: choice }
}

fn permanent(card: CardId) -> Action {
    target(Target::Card(card))
}

fn start_mode(game: &mut Game, card: CardId, mode: u16) {
    act(game, Action::AnnounceCast { card });
    act(game, Action::ChooseMode { mode });
}

fn start_activation(game: &mut Game, card: CardId, ability: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
}

fn settle_ordered(game: &mut Game) {
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(game, |action| matches!(action, Action::PutTrigger { .. }));
    }
    settle(game);
}

fn attack(game: &mut Game, card: CardId) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(game, Action::Attack { card });
    act(game, Action::FinishAttackers);
}

fn exact_token(game: &mut Game, owner: Player, recipe: u16) -> CardId {
    spawn(
        game,
        owner,
        Card::from_catalogue_id(recipe),
        Zone::Battlefield,
    )
}

fn tokens_of(game: &Game, p: Player, subtype: &str) -> usize {
    game.controlled_token_ids(p)
        .filter(|&id| game.object_view(id).has_subtype(subtype))
        .count()
}

fn finish_library_selection(game: &mut Game) {
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(game, Action::FinishLibrarySelection);
    }
}

#[test]
fn aven_heartstabber_rechecks_its_five_distinct_graveyard_values_and_mills_before_drawing() {
    let p = Player::P0;
    let mut game = scenario(p);
    let aven = put(&mut game, p, "Aven Heartstabber", Zone::Battlefield);
    for name in ["Forest", "Opt", "Bear Cub", "Inspiring Overseer", "Shock"] {
        put(&mut game, p, name, Zone::Graveyard);
    }
    assert_eq!(stats(&game, aven), (1, 1));
    assert!(game.keywords(aven).contains(Keywords::FLYING));
    assert!(!game.keywords(aven).contains(Keywords::DEATHTOUCH));
    let fifth = put(&mut game, p, "Hill Giant", Zone::Graveyard);
    assert_eq!(stats(&game, aven), (3, 3));
    assert!(game.keywords(aven).contains(Keywords::DEATHTOUCH));
    game.move_object(fifth, Zone::Exile);
    assert_eq!(stats(&game, aven), (1, 1));
    let draw = put(&mut game, p, "Opt", Zone::Library);
    let milled_a = put(&mut game, p, "Island", Zone::Library);
    let milled_b = put(&mut game, p, "Forest", Zone::Library);
    game.move_object(aven, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.object_view(milled_a).zone, Zone::Graveyard);
    assert_eq!(game.object_view(milled_b).zone, Zone::Graveyard);
    assert_eq!(game.object_view(draw).zone, Zone::Hand);
}

#[test]
fn black_market_tycoon_counts_only_its_controllers_treasures_at_upkeep() {
    let p = Player::P0;
    let mut game = scenario(p);
    let tycoon = put(&mut game, p, "Black Market Tycoon", Zone::Battlefield);
    exact_token(&mut game, p, 5302);
    exact_token(&mut game, p.other(), 5302);
    start_activation(&mut game, tycoon, 0);
    if game
        .legal_actions()
        .iter()
        .any(|action| matches!(action, Action::PayCosts { .. }))
    {
        pay(&mut game);
    }
    settle(&mut game);
    assert!(game.object_view(tycoon).tapped);
    assert_eq!(tokens_of(&game, p, "Treasure"), 2);
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 16);
    assert_eq!(game.state.players[p.other().index()].life, 20);
}

#[test]
fn body_dropper_pays_another_creature_and_forge_boss_fires_only_once_each_turn() {
    let p = Player::P0;
    let mut game = scenario(p);
    let dropper = put(&mut game, p, "Body Dropper", Zone::Battlefield);
    put(&mut game, p, "Forge Boss", Zone::Battlefield);
    let a = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let b = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let land = put(&mut game, p, "Forest", Zone::Battlefield);
    for (victim, expected) in [(a, 1), (b, 2)] {
        start_activation(&mut game, dropper, 0);
        for bad in [land, dropper] {
            let object = game.object_ref(bad);
            reject(&mut game, Action::ChooseAdditionalCost { object });
        }
        let object = game.object_ref(victim);
        act(&mut game, Action::ChooseAdditionalCost { object });
        pay(&mut game);
        settle_ordered(&mut game);
        assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
        assert_eq!(game.counter_count(dropper, CounterKind::PlusOne), expected);
        assert_eq!(game.state.players[p.other().index()].life, 18);
        assert!(game.keywords(dropper).contains(Keywords::MENACE));
    }
}

#[test]
fn brazen_upstart_privately_looks_at_five_and_only_reveals_a_creature_it_takes() {
    let p = Player::P0;
    let mut game = scenario(p);
    let brazen = put(&mut game, p, "Brazen Upstart", Zone::Battlefield);
    let bear = put(&mut game, p, "Bear Cub", Zone::Library);
    let noncreature = put(&mut game, p, "Opt", Zone::Library);
    assert!(game.keywords(brazen).contains(Keywords::VIGILANCE));
    game.move_object(brazen, Zone::Graveyard);
    game.prepare_triggers();
    passes(&mut game);
    assert!(game.observe(p).library_selection.is_some());
    assert!(
        game.observe(p.other())
            .library_selection
            .as_ref()
            .is_none_or(|choice| choice.candidates.is_empty())
    );
    reject(&mut game, Action::SelectLibrary { card: noncreature });
    let mut declined = game.clone();
    act(&mut declined, Action::FinishLibrarySelection);
    assert_eq!(declined.object_view(bear).zone, Zone::Library);
    act(&mut game, Action::SelectLibrary { card: bear });
    finish_library_selection(&mut game);
    assert_eq!(game.object_view(bear).zone, Zone::Hand);
    assert_eq!(game.object_view(noncreature).zone, Zone::Library);
}

#[test]
fn brokers_ascendancy_places_one_counter_of_each_relevant_kind() {
    let p = Player::P0;
    let mut game = scenario(p);
    put(&mut game, p, "Brokers Ascendancy", Zone::Battlefield);
    let own = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let jace = put(&mut game, p, "Jace, the Perfected Mind", Zone::Battlefield);
    game.add_counter(jace, CounterKind::Loyalty, 3);
    game.begin_step(Step::End);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.counter_count(own, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(enemy, CounterKind::PlusOne), 0);
    assert_eq!(game.counter_count(jace, CounterKind::Loyalty), 4);
}

#[test]
fn brokers_charm_damages_one_way_and_resolves_each_other_printed_mode() {
    let p = Player::P0;
    for mode in 0..3 {
        let mut game = scenario(p);
        let charm = put(&mut game, p, "Brokers Charm", Zone::Hand);
        let source = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
        let enemy = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
        let enchantment = put(
            &mut game,
            p.other(),
            "Brokers Ascendancy",
            Zone::Battlefield,
        );
        start_mode(&mut game, charm, mode);
        if mode == 0 {
            reject(&mut game, permanent(enemy));
            act(&mut game, permanent(source));
            reject(&mut game, permanent(source));
            act(&mut game, permanent(enemy));
        } else if mode == 1 {
            act(&mut game, permanent(enchantment));
        }
        pay(&mut game);
        settle(&mut game);
        match mode {
            0 => {
                assert_eq!(stats(&game, source), (3, 2));
                assert_eq!(game.object_view(source).damage, 0);
                assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
            }
            1 => assert!(!game.on_battlefield(enchantment)),
            _ => assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 2),
        }
    }
}

#[test]
fn cabaretti_ascendancy_can_reveal_a_creature_or_keep_the_declined_top_card_private() {
    let p = Player::P0;
    let mut game = scenario(p);
    put(&mut game, p, "Cabaretti Ascendancy", Zone::Battlefield);
    let top = put(&mut game, p, "Bear Cub", Zone::Library);
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    passes(&mut game);
    assert!(game.observe(p).library_selection.is_some());
    assert!(
        game.observe(p.other())
            .library_selection
            .as_ref()
            .is_none_or(|choice| choice.candidates.is_empty())
    );
    let mut take = game.clone();
    act(&mut take, Action::SelectLibrary { card: top });
    finish_library_selection(&mut take);
    assert_eq!(take.object_view(top).zone, Zone::Hand);
    act(&mut game, Action::FinishLibrarySelection);
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    assert_eq!(game.state.players[p.index()].library.last(), Some(&top));
}

#[test]
fn cabaretti_charm_uses_live_creature_count_buffs_all_creatures_and_creates_citizens() {
    let p = Player::P0;
    for mode in 0..3 {
        let mut game = scenario(p);
        let charm = put(&mut game, p, "Cabaretti Charm", Zone::Hand);
        let own = put(&mut game, p, "Bear Cub", Zone::Battlefield);
        let other = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
        let enemy = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
        start_mode(&mut game, charm, mode);
        if mode == 0 {
            act(&mut game, permanent(enemy));
        }
        pay(&mut game);
        settle(&mut game);
        match mode {
            0 => assert_eq!(game.object_view(enemy).damage, 2),
            1 => {
                for creature in [own, other] {
                    assert_eq!(stats(&game, creature), (3, 3));
                    assert!(game.keywords(creature).contains(Keywords::TRAMPLE));
                }
                assert_eq!(stats(&game, enemy), (3, 3));
            }
            _ => assert_eq!(tokens_of(&game, p, "Citizen"), 2),
        }
    }
}

#[test]
fn celestial_regulator_taps_even_without_a_counter_and_denies_only_the_next_step_with_one() {
    let p = Player::P0;
    for has_counter in [false, true] {
        let mut game = scenario(p);
        let regulator = put(&mut game, p, "Celestial Regulator", Zone::Hand);
        let own = put(&mut game, p, "Bear Cub", Zone::Battlefield);
        let enemy = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
        cast(&mut game, regulator, None);
        passes(&mut game);
        reject(&mut game, permanent(own));
        act(&mut game, permanent(enemy));
        if has_counter {
            game.add_counter(own, CounterKind::Time, 1);
        }
        settle(&mut game);
        assert!(game.keywords(regulator).contains(Keywords::FLYING));
        assert!(game.object_view(enemy).tapped);
        assert_eq!(game.counter_count(enemy, CounterKind::Stun), 0);
        game.state.active = p.other();
        game.untap_active_player();
        assert_eq!(game.object_view(enemy).tapped, has_counter);
        game.untap_active_player();
        assert!(!game.object_view(enemy).tapped);
    }
}

#[test]
fn groundbreaker_equips_citizens_for_one_and_civil_servant_can_tap_a_sick_citizen() {
    let p = Player::P0;
    let mut game = scenario(p);
    let gear = put(&mut game, p, "Ceremonial Groundbreaker", Zone::Battlefield);
    let civil = put(&mut game, p, "Civil Servant", Zone::Battlefield);
    let citizen = exact_token(&mut game, p, 7240);
    let bear = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    start_activation(&mut game, gear, 0);
    reject(&mut game, permanent(bear));
    act(&mut game, permanent(civil));
    assert_eq!(game.observe(p).payment_request.unwrap().generic, 1);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, civil), (4, 4));
    assert!(game.keywords(civil).contains(Keywords::TRAMPLE));
    game.state.objects[citizen as usize].summoning_sick = true;
    attack(&mut game, civil);
    passes(&mut game);
    let object = game.object_ref(bear);
    reject(&mut game, Action::ChooseAdditionalCost { object });
    let object = game.object_ref(citizen);
    act(&mut game, Action::ChooseAdditionalCost { object });
    act(&mut game, Action::PayResolutionMana { payment: [0; 6] });
    assert!(game.object_view(citizen).tapped);
    assert_eq!(stats(&game, civil), (5, 4));
    assert!(game.keywords(civil).contains(Keywords::LIFELINK));

    let mut regular = scenario(p);
    let gear = put(
        &mut regular,
        p,
        "Ceremonial Groundbreaker",
        Zone::Battlefield,
    );
    let bear = put(&mut regular, p, "Bear Cub", Zone::Battlefield);
    start_activation(&mut regular, gear, 1);
    act(&mut regular, permanent(bear));
    assert_eq!(regular.observe(p).payment_request.unwrap().generic, 3);
    pay(&mut regular);
    settle(&mut regular);
    assert_eq!(stats(&regular, bear), (4, 3));
}

#[test]
fn cormela_funds_only_instant_or_sorcery_spells_and_can_return_one_from_graveyard() {
    let p = Player::P0;
    let mut game = scenario(p);
    let cormela = put(&mut game, p, "Cormela, Glamour Thief", Zone::Battlefield);
    let shock = put(&mut game, p, "Shock", Zone::Hand);
    let creature = put(&mut game, p, "Bear Cub", Zone::Hand);
    let grave = put(&mut game, p, "Opt", Zone::Graveyard);
    let wrong = put(&mut game, p, "Bear Cub", Zone::Graveyard);
    assert!(game.keywords(cormela).contains(Keywords::HASTE));
    game.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
    choose(&mut game, |action| {
        matches!(action, Action::ActivateMana {
        card, production: [0, 1, 1, 1, 0, 0], ..
    } if *card == cormela)
    });
    assert!(game.object_view(cormela).tapped);
    assert_eq!(game.state.players[p.index()].mana, [0, 1, 1, 1, 0, 0]);
    reject(&mut game, Action::AnnounceCast { card: creature });
    cast(&mut game, shock, Some(Target::Player(p.other())));
    settle(&mut game);
    assert_eq!(game.state.players[p.other().index()].life, 18);

    game.move_object(cormela, Zone::Graveyard);
    game.prepare_triggers();
    reject(&mut game, permanent(wrong));
    act(&mut game, permanent(grave));
    settle(&mut game);
    assert_eq!(game.object_view(grave).zone, Zone::Hand);
    assert_eq!(game.object_view(wrong).zone, Zone::Graveyard);
}

#[test]
fn corpse_appraiser_starts_its_private_selection_only_after_a_successful_exile() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Corpse Appraiser", Zone::Hand);
    let victim = put(&mut game, p.other(), "Bear Cub", Zone::Graveyard);
    let wrong = put(&mut game, p, "Opt", Zone::Graveyard);
    let picked = put(&mut game, p, "Shock", Zone::Library);
    let remaining = put(&mut game, p, "Opt", Zone::Library);
    cast(&mut game, source, None);
    passes(&mut game);
    reject(&mut game, permanent(wrong));
    act(&mut game, permanent(victim));
    let mut stale = game.clone();
    stale.move_object(victim, Zone::Hand);
    settle(&mut stale);
    assert_eq!(stale.object_view(picked).zone, Zone::Library);
    passes(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Exile);
    assert!(game.observe(p).library_selection.is_some());
    assert!(
        game.observe(p.other())
            .library_selection
            .as_ref()
            .is_none_or(|choice| choice.candidates.is_empty())
    );
    act(&mut game, Action::SelectLibrary { card: picked });
    finish_library_selection(&mut game);
    assert_eq!(game.object_view(picked).zone, Zone::Hand);
    assert_eq!(game.object_view(remaining).zone, Zone::Graveyard);
}

#[test]
fn corpse_explosion_freezes_exiled_power_and_fatal_grudge_accepts_either_paid_type() {
    let p = Player::P0;
    let mut game = scenario(p);
    let explosion = put(&mut game, p, "Corpse Explosion", Zone::Hand);
    let donor = put(&mut game, p, "Hill Giant", Zone::Graveyard);
    let own = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let walker = put(
        &mut game,
        p.other(),
        "Jace, the Perfected Mind",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 4);
    act(&mut game, Action::AnnounceCast { card: explosion });
    let object = game.object_ref(donor);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay(&mut game);
    assert_eq!(game.object_view(donor).zone, Zone::Exile);
    game.move_object(donor, Zone::Hand);
    settle(&mut game);
    assert_eq!(game.object_view(own).zone, Zone::Graveyard);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 1);
    assert_eq!(game.state.players[p.other().index()].life, 20);

    let grudge = put(&mut game, p, "Fatal Grudge", Zone::Hand);
    let donor = put(&mut game, p, "Gingerbrute", Zone::Battlefield);
    let enemy_creature = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let enemy_artifact = put(&mut game, p.other(), "Candy Trail", Zone::Battlefield);
    let enemy_land = put(&mut game, p.other(), "Forest", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: grudge });
    let object = game.object_ref(donor);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay(&mut game);
    passes(&mut game);
    let object = game.object_ref(enemy_land);
    reject(&mut game, Action::Sacrifice { object });
    for id in [enemy_creature, enemy_artifact] {
        let mut branch = game.clone();
        let object = branch.object_ref(id);
        act(&mut branch, Action::Sacrifice { object });
        assert_eq!(branch.object_view(id).zone, Zone::Graveyard);
        assert_eq!(branch.state.players[p.index()].cards_drawn_this_turn, 1);
    }
}

#[test]
fn crew_captain_and_fleetfoot_dancer_attack_on_entry_with_their_printed_keywords() {
    let p = Player::P0;
    let mut game = scenario(p);
    let captain = put(&mut game, p, "Crew Captain", Zone::Hand);
    let dancer = put(&mut game, p, "Fleetfoot Dancer", Zone::Hand);
    cast(&mut game, captain, None);
    settle(&mut game);
    cast(&mut game, dancer, None);
    settle(&mut game);
    assert!(
        game.keywords(captain)
            .contains(Keywords::HASTE.union(Keywords::INDESTRUCTIBLE))
    );
    assert!(
        game.keywords(dancer).contains(
            Keywords::HASTE
                .union(Keywords::LIFELINK)
                .union(Keywords::TRAMPLE)
        )
    );
    let mut next = game.clone();
    next.begin_step(Step::End);
    passes(&mut next);
    assert!(!next.keywords(captain).contains(Keywords::INDESTRUCTIBLE));
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for card in [captain, dancer] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    assert_eq!(game.state.attackers.len(), 2);
}

#[test]
fn darling_boosts_other_citizens_and_disciplined_duelist_enters_with_its_shield() {
    let p = Player::P0;
    let mut game = scenario(p);
    let darling = put(&mut game, p, "Darling of the Masses", Zone::Battlefield);
    let duelist = put(&mut game, p, "Disciplined Duelist", Zone::Hand);
    let old_citizen = exact_token(&mut game, p, 7240);
    assert_eq!(stats(&game, darling), (2, 4));
    assert_eq!(stats(&game, old_citizen), (2, 1));
    cast(&mut game, duelist, None);
    settle(&mut game);
    assert_eq!(game.counter_count(duelist, CounterKind::Shield), 1);
    assert!(game.keywords(duelist).contains(Keywords::DOUBLE_STRIKE));
    let shock = put(&mut game, p, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Card(duelist)));
    settle(&mut game);
    assert!(game.on_battlefield(duelist));
    assert_eq!(game.counter_count(duelist, CounterKind::Shield), 0);
    attack(&mut game, darling);
    settle(&mut game);
    assert_eq!(tokens_of(&game, p, "Citizen"), 2);
}

#[test]
fn endless_detour_lets_the_owner_choose_for_grave_cards_permanents_and_spells() {
    let p = Player::P0;
    for mode in 0..3 {
        let mut game = scenario(if mode == 2 { p.other() } else { p });
        let detour = put(&mut game, p, "Endless Detour", Zone::Hand);
        let id = match mode {
            0 => put(&mut game, p.other(), "Forest", Zone::Graveyard),
            1 => put(&mut game, p.other(), "Bear Cub", Zone::Battlefield),
            _ => put(&mut game, p.other(), "Void Rend", Zone::Hand),
        };
        let choice = if mode == 2 {
            let creature = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
            cast(&mut game, id, Some(Target::Card(creature)));
            let stack = game.state.stack.last().unwrap().id;
            act(&mut game, Action::Pass);
            Target::Stack(stack)
        } else {
            Target::Card(id)
        };
        cast(&mut game, detour, Some(choice));
        passes(&mut game);
        assert_eq!(game.actor(), Some(p.other()));
        let object = game.object_ref(id);
        for destination in [LibraryDestination::Top, LibraryDestination::Bottom] {
            let mut branch = game.clone();
            act(
                &mut branch,
                Action::ChooseLibraryDestination {
                    object,
                    destination,
                },
            );
            assert_eq!(branch.object_view(id).zone, Zone::Library);
            let library = &branch.state.players[p.other().index()].library;
            let selected = if destination == LibraryDestination::Top {
                library.last()
            } else {
                library.first()
            };
            assert_eq!(selected, Some(&id));
        }
    }
}

#[test]
fn evelyn_uses_both_libraries_and_only_one_linked_play_from_a_player_scoped_cohort() {
    let p = Player::P0;
    let mut game = scenario(p);
    let evelyn = put(&mut game, p, "Evelyn, the Covetous", Zone::Hand);
    let own = put(&mut game, p, "Forest", Zone::Library);
    let stolen = put(&mut game, p.other(), "Shock", Zone::Library);
    assert!(game.keywords(evelyn).contains(Keywords::FLASH));
    cast(&mut game, evelyn, None);
    settle(&mut game);
    for card in [own, stolen] {
        assert_eq!(game.object_view(card).zone, Zone::Exile);
        assert_eq!(game.counter_count(card, CounterKind::Collection), 1);
    }
    let source = game.object_ref(evelyn);
    let object = game.object_ref(stolen);
    let cast = Action::AnnounceLinkedPaid {
        object,
        source,
        face: CastFace::Normal,
        flash_surcharge: false,
    };
    let play = Action::PlayCollectedExileLand {
        object: game.object_ref(own),
        source,
    };
    let mut use_land = game.clone();
    act(&mut use_land, play.clone());
    assert!(use_land.on_battlefield(own));
    reject(&mut use_land, cast.clone());
    game.state.players[p.index()].mana = [0, 0, 0, 0, 1, 0];
    act(&mut game, cast);
    act(&mut game, target(Target::Player(p.other())));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[p.other().index()].life, 18);
    reject(&mut game, play);
}

#[test]
fn exotic_pets_distributes_distinct_kinds_only_to_the_exact_two_unblockable_fish() {
    let p = Player::P0;
    let mut game = scenario(p);
    let spell = put(&mut game, p, "Exotic Pets", Zone::Hand);
    let donor = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let opponent = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let prior = exact_token(&mut game, p, 7232);
    game.add_counter(donor, CounterKind::PlusOne, 3);
    game.add_counter(donor, CounterKind::Shield, 2);
    game.add_counter(opponent, CounterKind::Charge, 1);
    cast(&mut game, spell, None);
    passes(&mut game);
    let object = game.object_ref(prior);
    reject(&mut game, Action::ChooseEffectObject { object });
    let created = game
        .controlled_token_ids(p)
        .find(|&id| id != prior)
        .unwrap();
    let object = game.object_ref(created);
    act(&mut game, Action::ChooseEffectObject { object });
    act(&mut game, Action::ChooseEffectObject { object });
    assert_eq!(game.counter_count(created, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(created, CounterKind::Shield), 1);
    assert_eq!(game.counter_count(created, CounterKind::Charge), 0);
    assert!(game.keywords(created).contains(Keywords::CANT_BE_BLOCKED));
    assert_eq!(tokens_of(&game, p, "Fish"), 3);
}

fn ordered_clause(game: &mut Game, expected: CastCostClause) {
    let actor = game.actor().unwrap();
    let clause = game
        .observe(actor)
        .cast_costs
        .unwrap()
        .clauses
        .iter()
        .position(|row| row.clause == expected && !row.paid)
        .unwrap() as u16;
    act(game, Action::ChooseCastCost { clause });
}

#[test]
fn falco_keeps_the_library_top_private_and_spends_an_exact_controlled_counter_for_each_cast() {
    let p = Player::P0;
    let mut game = scenario(p);
    let falco = put(&mut game, p, "Falco Spara, Pactweaver", Zone::Hand);
    cast(&mut game, falco, None);
    settle(&mut game);
    assert_eq!(game.counter_count(falco, CounterKind::Shield), 1);
    assert!(
        game.keywords(falco)
            .contains(Keywords::FLYING.union(Keywords::TRAMPLE))
    );
    let donor = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    game.add_counter(donor, CounterKind::Charge, 2);
    game.add_counter(enemy, CounterKind::Charge, 1);
    let a = put(&mut game, p, "Shock", Zone::Library);
    let b = put(&mut game, p, "Shock", Zone::Library);
    for top in [b, a] {
        assert_eq!(
            game.observe(p).known_library_top[p.index()].unwrap().object,
            game.object_ref(top)
        );
        assert!(game.observe(p.other()).known_library_top[p.index()].is_none());
        let object = game.object_ref(top);
        choose(&mut game, |action| {
            matches!(action,
            Action::AnnounceLibraryTop { object: offered, .. } if *offered == object)
        });
        act(&mut game, target(Target::Player(p.other())));
        act(&mut game, Action::BeginOrderedCosts);
        ordered_clause(&mut game, CastCostClause::OriginCounters(1));
        let object = game.object_ref(enemy);
        reject(
            &mut game,
            Action::ChooseCreatureCounterCost {
                object,
                counter: CounterKind::Charge,
            },
        );
        let object = game.object_ref(donor);
        act(
            &mut game,
            Action::ChooseCreatureCounterCost {
                object,
                counter: CounterKind::Charge,
            },
        );
        ordered_clause(&mut game, CastCostClause::Mana);
        pay(&mut game);
        settle(&mut game);
    }
    assert_eq!(game.counter_count(donor, CounterKind::Charge), 0);
    assert_eq!(game.counter_count(enemy, CounterKind::Charge), 1);
    assert_eq!(game.state.players[p.other().index()].life, 16);
}

#[test]
fn glamorous_outlaw_grants_ubr_until_its_own_exile_cast_then_damages_and_scries() {
    let p = Player::P0;
    let mut game = scenario(p);
    let outlaw = put(&mut game, p, "Glamorous Outlaw", Zone::Hand);
    let land = put(&mut game, p, "Forest", Zone::Battlefield);
    let last = put(&mut game, p, "Opt", Zone::Library);
    let top = put(&mut game, p, "Shock", Zone::Library);
    start_activation(&mut game, outlaw, 0);
    act(&mut game, permanent(land));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(outlaw).zone, Zone::Exile);
    let grantor = game.object_ref(outlaw);
    for n in 0..6 {
        let mut production = [0; 6];
        production[n] = 1;
        let choice = Action::TapGrantedMana {
            card: land,
            grantor,
            production,
        };
        assert_eq!(game.legal_actions().contains(&choice), (1..=3).contains(&n));
    }
    act(&mut game, Action::AnnounceExile { card: outlaw });
    pay(&mut game);
    passes(&mut game);
    passes(&mut game);
    assert_eq!(game.state.players[p.other().index()].life, 18);
    assert!(game.observe(p).library_choice.is_some());
    assert!(game.observe(p.other()).library_choice.is_none());
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Bottom,
        },
    );
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: last,
            destination: LibraryDestination::Top,
        },
    );
    assert!(game.on_battlefield(outlaw));
    assert!(!game.legal_actions().iter().any(|action| matches!(action, Action::TapGrantedMana { grantor: source, .. } if *source == grantor)));
}
