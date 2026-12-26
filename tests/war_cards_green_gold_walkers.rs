use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn owner() -> Player {
    Player::P0
}

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn activate(game: &mut Game, card: CardId, ability: u16, target: Option<Target>) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    if let Some(target) = target {
        act(game, Action::ChooseTarget { target });
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn walker(game: &mut Game, player: Player, name: &str) -> CardId {
    let card = put(game, player, name, Zone::Hand);
    cast(game, card, None);
    settle(game);
    card
}

fn choose_search(game: &mut Game, card: CardId) {
    act(game, Action::ChooseSearch { card });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(game, Action::FinishSearch);
    }
}

fn select_library(game: &mut Game, card: CardId) {
    act(game, Action::SelectLibrary { card });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(game, Action::FinishLibrarySelection);
    }
}

#[test]
fn arlinn_grants_entry_counters_and_creates_a_wolf_with_one_counter() {
    let player = owner();
    let mut game = scenario(player);
    let arlinn = walker(&mut game, player, "Arlinn, Voice of the Pack");
    assert_eq!(game.counter_count(arlinn, CounterKind::Loyalty), 7);
    let ordinary = put(&mut game, player, "Bear Cub", Zone::Hand);
    cast(&mut game, ordinary, None);
    settle(&mut game);
    assert_eq!(game.counter_count(ordinary, CounterKind::PlusOne), 0);
    activate(&mut game, arlinn, 0, None);
    settle(&mut game);
    let wolf = game.controlled_token_ids(player).next().unwrap();
    assert!(game.has_subtype(wolf, "Wolf"));
    assert_eq!(stats(&game, wolf), (3, 3));
    assert_eq!(game.counter_count(wolf, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(arlinn, CounterKind::Loyalty), 5);
}

#[test]
fn awakening_keeps_a_tapped_forest_and_makes_it_a_named_legendary_elemental() {
    let player = owner();
    let mut game = scenario(player);
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    let spell = put(&mut game, player, "Awakening of Vitu-Ghazi", Zone::Hand);
    act(&mut game, Action::TapMana { card: land });
    cast(&mut game, spell, Some(Target::Card(land)));
    settle(&mut game);
    let result = game.object_view(land);
    assert_eq!(result.name(), "Vitu-Ghazi");
    assert_eq!(result.kinds & 3, 3);
    assert!(result.tapped && result.is_legendary());
    assert!(result.has_subtype("Forest") && result.has_subtype("Elemental"));
    assert!(result.keywords.contains(Keywords::HASTE));
    assert_eq!(stats(&game, land), (9, 9));
    game.finish_cleanup();
    assert_eq!(stats(&game, land), (9, 9));
}

#[test]
fn band_together_uses_two_distinct_real_creature_damage_sources() {
    let player = owner();
    let mut game = scenario(player);
    let one = put(&mut game, player, "Healer's Hawk", Zone::Battlefield);
    let two = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let target = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let spell = put(&mut game, player, "Band Together", Zone::Hand);
    announce(
        &mut game,
        spell,
        &[Target::Card(one), Target::Card(two), Target::Card(target)],
    );
    settle(&mut game);
    assert_eq!(game.object_view(target).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].life, 21);
    assert_eq!(game.object_view(one).damage, 0);
    assert_eq!(game.object_view(two).damage, 0);
}

#[test]
fn finale_of_devastation_reanimates_then_grants_the_declared_x_and_haste() {
    let player = owner();
    let mut game = scenario(player);
    let ally = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let found = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    let enemy = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let spell = put(&mut game, player, "Finale of Devastation", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseX { value: 10 });
    pay(&mut game);
    passes(&mut game);
    let original = game.state.players[player.index()].library.clone();
    act(
        &mut game,
        Action::ChooseSearchZones {
            library: false,
            graveyard: true,
        },
    );
    choose_search(&mut game, found);
    settle(&mut game);
    for creature in [ally, found] {
        assert_eq!(stats(&game, creature), (12, 12));
        assert!(game.keywords(creature).contains(Keywords::HASTE));
    }
    assert_eq!(stats(&game, enemy), (2, 2));
    assert_eq!(game.state.players[player.index()].library, original);
}

#[test]
fn jiang_places_a_counter_and_its_recipient_can_tap_for_chosen_mana() {
    let player = owner();
    let mut game = scenario(player);
    let jiang = walker(&mut game, player, "Jiang Yanggu, Wildcrafter");
    let recipient = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    activate(&mut game, jiang, 0, Some(Target::Card(recipient)));
    settle(&mut game);
    assert_eq!(game.counter_count(jiang, CounterKind::Loyalty), 2);
    assert_eq!(game.counter_count(recipient, CounterKind::PlusOne), 1);
    let grantor = game.object_ref(jiang);
    let production = [0, 0, 1, 0, 0, 0];
    game.clear_step_mana(false, false);
    act(
        &mut game,
        Action::TapGrantedMana {
            card: recipient,
            grantor,
            production,
        },
    );
    assert_eq!(game.state.players[player.index()].mana, production);
}

#[test]
fn nissas_triumph_expands_its_land_search_only_with_a_controlled_nissa_walker() {
    for with_nissa in [false, true] {
        let player = owner();
        let mut game = scenario(player);
        if with_nissa {
            walker(&mut game, player, "Nissa, Who Shakes the World");
        }
        let forest = put(&mut game, player, "Forest", Zone::Library);
        let other_land = put(&mut game, player, "Mountain", Zone::Library);
        let spell = put(&mut game, player, "Nissa's Triumph", Zone::Hand);
        cast(&mut game, spell, None);
        passes(&mut game);
        assert_eq!(
            game.legal_actions()
                .contains(&Action::ChooseSearch { card: other_land }),
            with_nissa
        );
        choose_search(&mut game, if with_nissa { other_land } else { forest });
        settle(&mut game);
        assert_eq!(
            game.object_view(if with_nissa { other_land } else { forest })
                .zone,
            Zone::Hand
        );
    }
}

#[test]
fn nissa_doubles_forest_mana_animates_a_land_and_her_emblem_protects_the_tapped_search_results() {
    let player = owner();
    let mut game = scenario(player);
    let nissa = walker(&mut game, player, "Nissa, Who Shakes the World");
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    game.clear_step_mana(false, false);
    act(&mut game, Action::TapMana { card: land });
    assert_eq!(game.state.players[player.index()].mana, [0, 0, 0, 0, 2, 0]);
    activate(&mut game, nissa, 0, Some(Target::Card(land)));
    settle(&mut game);
    let view = game.object_view(land);
    assert_eq!(view.kinds & 3, 3);
    assert_eq!(stats(&game, land), (3, 3));
    assert!(!view.tapped);
    assert!(
        view.keywords
            .contains(Keywords::VIGILANCE.union(Keywords::HASTE))
    );
    assert!(view.has_subtype("Forest") && view.has_subtype("Elemental"));

    let mut game = scenario(player);
    let nissa = walker(&mut game, player, "Nissa, Who Shakes the World");
    game.add_counter(nissa, CounterKind::Loyalty, 3);
    let dual = put(&mut game, player, "Ketria Triome", Zone::Library);
    let island = put(&mut game, player, "Island", Zone::Library);
    activate(&mut game, nissa, 1, None);
    passes(&mut game);
    assert_eq!(game.object_view(nissa).zone, Zone::Graveyard);
    reject(&mut game, Action::ChooseSearch { card: island });
    choose_search(&mut game, dual);
    settle(&mut game);
    let view = game.object_view(dual);
    assert_eq!(view.zone, Zone::Battlefield);
    assert!(view.tapped && view.keywords.contains(Keywords::INDESTRUCTIBLE));
}

#[test]
fn viviens_arkbow_pays_x_tap_and_discard_before_its_private_creature_pick() {
    let player = owner();
    let mut game = scenario(player);
    let arkbow = put(&mut game, player, "Vivien's Arkbow", Zone::Battlefield);
    let discarded = put(&mut game, player, "Forest", Zone::Hand);
    let too_big = put(&mut game, player, "Hill Giant", Zone::Library);
    let chosen = put(&mut game, player, "Bear Cub", Zone::Library);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: arkbow,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(&mut game, Action::ChooseX { value: 2 });
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    let object = game.object_ref(discarded);
    act(&mut game, Action::ChooseAdditionalCost { object });
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert!(game.object_view(arkbow).tapped);
    assert_eq!(game.object_view(discarded).zone, Zone::Graveyard);
    passes(&mut game);
    assert!(game.observe(player.other()).library_selection.is_none());
    reject(&mut game, Action::SelectLibrary { card: too_big });
    select_library(&mut game, chosen);
    settle(&mut game);
    assert_eq!(game.object_view(chosen).zone, Zone::Battlefield);
}

#[test]
fn vivien_grants_flash_and_reach_vigilance_and_keeps_a_private_creature_cast_permission() {
    let player = owner();
    let mut game = scenario(player);
    let vivien = walker(&mut game, player, "Vivien, Champion of the Wilds");
    let creature = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut game, player, "Bear Cub", Zone::Hand);
    activate(&mut game, vivien, 0, Some(Target::Card(creature)));
    settle(&mut game);
    assert!(
        game.keywords(creature)
            .contains(Keywords::REACH.union(Keywords::VIGILANCE))
    );
    game.state.step = Step::BeginCombat;
    assert!(
        game.legal_actions()
            .contains(&Action::AnnounceCast { card: spell })
    );

    let mut game = scenario(player);
    let vivien = walker(&mut game, player, "Vivien, Champion of the Wilds");
    let card = put(&mut game, player, "Bear Cub", Zone::Library);
    activate(&mut game, vivien, 1, None);
    passes(&mut game);
    assert!(game.observe(player.other()).library_selection.is_none());
    select_library(&mut game, card);
    while let Some(action) = game
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::OrderLibraryBottom { .. }))
    {
        act(&mut game, action);
    }
    settle(&mut game);
    assert_eq!(game.object_view(card).zone, Zone::Exile);
    game.move_object(vivien, Zone::Graveyard);
    assert!(
        game.legal_actions()
            .iter()
            .any(|a| matches!(a, Action::AnnounceExile { card: offered } if *offered == card))
    );
}

#[test]
fn ajani_grants_vigilance_and_moves_the_correct_loyalty_and_creature_counters() {
    let player = owner();
    let mut game = scenario(player);
    let ajani = walker(&mut game, player, "Ajani, the Greathearted");
    let ally = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let other = walker(&mut game, player, "Vivien, Arkbow Ranger");
    assert!(game.keywords(ally).contains(Keywords::VIGILANCE));
    let mut life = game.clone();
    activate(&mut life, ajani, 0, None);
    settle(&mut life);
    assert_eq!(life.state.players[player.index()].life, 23);
    activate(&mut game, ajani, 1, None);
    settle(&mut game);
    assert_eq!(game.counter_count(ally, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(ajani, CounterKind::Loyalty), 3);
    assert_eq!(game.counter_count(other, CounterKind::Loyalty), 5);
}

#[test]
fn angraths_rampage_lets_the_targeted_player_choose_the_matching_sacrifice() {
    for (mode, name) in [
        (0, "Mazemind Tome"),
        (1, "Bear Cub"),
        (2, "Vivien, Arkbow Ranger"),
    ] {
        let player = owner();
        let opponent = player.other();
        let mut game = scenario(player);
        let spell = put(&mut game, player, "Angrath's Rampage", Zone::Hand);
        let target = put(&mut game, opponent, name, Zone::Battlefield);
        if mode == 2 {
            game.add_counter(target, CounterKind::Loyalty, 4);
        }
        let unrelated = put(&mut game, opponent, "Forest", Zone::Battlefield);
        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, Action::ChooseMode { mode });
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(opponent),
            },
        );
        pay(&mut game);
        passes(&mut game);
        assert_eq!(game.semantic_actor(), Some(opponent));
        let wrong = game.object_ref(unrelated);
        reject(&mut game, Action::Sacrifice { object: wrong });
        let object = game.object_ref(target);
        act(&mut game, Action::Sacrifice { object });
        assert_eq!(game.object_view(target).zone, Zone::Graveyard);
    }
}

#[test]
fn angrath_gives_his_creatures_menace_and_amasses_a_zombie_army() {
    let player = owner();
    let mut game = scenario(player);
    let angrath = walker(&mut game, player, "Angrath, Captain of Chaos");
    let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let enemy = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    assert!(game.keywords(ally).contains(Keywords::MENACE));
    assert!(!game.keywords(enemy).contains(Keywords::MENACE));
    activate(&mut game, angrath, 0, None);
    settle(&mut game);
    let army = game.controlled_token_ids(player).next().unwrap();
    assert!(game.has_subtype(army, "Army") && game.has_subtype(army, "Zombie"));
    assert_eq!(stats(&game, army), (2, 2));
    assert!(game.keywords(army).contains(Keywords::MENACE));
}

#[test]
fn ashiok_exiles_the_opponents_graveyard_after_milling_either_player() {
    let player = owner();
    let opponent = player.other();
    let mut game = scenario(player);
    let ashiok = walker(&mut game, player, "Ashiok, Dream Render");
    let their_card = put(&mut game, opponent, "Bear Cub", Zone::Graveyard);
    let before = game.state.players[player.index()].library.len();
    activate(&mut game, ashiok, 0, Some(Target::Player(player)));
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].library.len(), before - 4);
    assert_eq!(game.object_view(their_card).zone, Zone::Exile);
    assert!(game.library_search_prohibited(opponent, opponent, opponent));
    assert!(!game.library_search_prohibited(player, player, player));
}

#[test]
fn bioessence_hydra_counts_existing_loyalty_and_receives_positive_loyalty_placements() {
    let player = owner();
    let mut game = scenario(player);
    let ajani = walker(&mut game, player, "Ajani, the Greathearted");
    let hydra = put(&mut game, player, "Bioessence Hydra", Zone::Hand);
    cast(&mut game, hydra, None);
    settle(&mut game);
    assert_eq!(game.counter_count(hydra, CounterKind::PlusOne), 5);
    assert!(game.keywords(hydra).contains(Keywords::TRAMPLE));
    activate(&mut game, ajani, 0, None);
    settle(&mut game);
    assert_eq!(game.counter_count(hydra, CounterKind::PlusOne), 6);
}

#[test]
fn cruel_celebrant_drains_when_it_or_another_owned_side_walker_dies() {
    let player = owner();
    let mut game = scenario(player);
    let celebrant = put(&mut game, player, "Cruel Celebrant", Zone::Battlefield);
    let walker = walker(&mut game, player, "Ajani, the Greathearted");
    let murder = put(&mut game, player, "Hero's Downfall", Zone::Hand);
    cast(&mut game, murder, Some(Target::Card(walker)));
    settle(&mut game);
    let murder = put(&mut game, player, "Murder", Zone::Hand);
    cast(&mut game, murder, Some(Target::Card(celebrant)));
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 22);
    assert_eq!(game.state.players[player.other().index()].life, 18);
}

#[test]
fn deathsprout_destroys_and_deploys_a_basic_tapped_and_despark_exiles_by_live_mana_value() {
    let player = owner();
    let mut game = scenario(player);
    let creature = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let forest = put(&mut game, player, "Forest", Zone::Library);
    let nonbasic = put(&mut game, player, "Ketria Triome", Zone::Library);
    let spell = put(&mut game, player, "Deathsprout", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(creature)));
    passes(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
    reject(&mut game, Action::ChooseSearch { card: nonbasic });
    choose_search(&mut game, forest);
    assert_eq!(game.object_view(forest).zone, Zone::Battlefield);
    assert!(game.object_view(forest).tapped);

    let small = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let big = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let despark = put(&mut game, player, "Despark", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: despark });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(small),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(big),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(big).zone, Zone::Exile);
}

#[test]
fn domris_ambush_puts_a_counter_on_the_dealer_before_it_damages_the_other_creature() {
    let player = owner();
    let mut game = scenario(player);
    let dealer = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let victim = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let card = put(&mut game, player, "Domri's Ambush", Zone::Hand);
    announce(
        &mut game,
        card,
        &[Target::Card(dealer), Target::Card(victim)],
    );
    settle(&mut game);
    assert_eq!(stats(&game, dealer), (3, 3));
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
}

#[test]
fn dovins_veto_counters_a_noncreature_spell_even_when_negate_targets_it() {
    let player = owner();
    let opponent = player.other();
    let mut game = scenario(opponent);
    let opt = put(&mut game, opponent, "Opt", Zone::Hand);
    let veto = put(&mut game, player, "Dovin's Veto", Zone::Hand);
    let negate = put(&mut game, opponent, "Negate", Zone::Hand);
    cast(&mut game, opt, None);
    act(&mut game, Action::Pass);
    cast(&mut game, veto, Some(Target::Spell(opt)));
    act(&mut game, Action::Pass);
    cast(&mut game, negate, Some(Target::Spell(veto)));
    settle(&mut game);
    assert_eq!(game.object_view(opt).zone, Zone::Graveyard);
    assert_eq!(
        game.state.players[opponent.index()].cards_drawn_this_turn,
        0
    );
}

#[test]
fn elite_guardmage_draws_and_gains_life_while_huatlis_raptor_proliferates() {
    let player = owner();
    let mut game = scenario(player);
    let guard = put(&mut game, player, "Elite Guardmage", Zone::Hand);
    let top = game.top_library_card(player).unwrap();
    cast(&mut game, guard, None);
    settle(&mut game);
    assert!(game.keywords(guard).contains(Keywords::FLYING));
    assert_eq!(game.state.players[player.index()].life, 23);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
    let raptor = put(&mut game, player, "Huatli's Raptor", Zone::Hand);
    game.add_counter(guard, CounterKind::PlusOne, 1);
    cast(&mut game, raptor, None);
    passes(&mut game);
    passes(&mut game);
    let object = game.object_ref(guard);
    act(&mut game, Action::ProliferatePermanent { object });
    act(&mut game, Action::FinishProliferate);
    assert!(game.keywords(raptor).contains(Keywords::VIGILANCE));
    assert_eq!(game.counter_count(guard, CounterKind::PlusOne), 2);
}

#[test]
fn living_twister_damages_after_discarding_a_land_and_returns_only_a_tapped_land() {
    let player = owner();
    let mut game = scenario(player);
    let twister = put(&mut game, player, "Living Twister", Zone::Battlefield);
    let land = put(&mut game, player, "Forest", Zone::Hand);
    let nonland = put(&mut game, player, "Bear Cub", Zone::Hand);
    let tapped = put(&mut game, player, "Mountain", Zone::Battlefield);
    let untapped = put(&mut game, player, "Island", Zone::Battlefield);
    act(&mut game, Action::TapMana { card: tapped });
    activate(&mut game, twister, 0, Some(Target::Player(player.other())));
    let incorrect = game.object_ref(nonland);
    reject(
        &mut game,
        Action::ChooseAdditionalCost { object: incorrect },
    );
    let object = game.object_ref(land);
    act(&mut game, Action::ChooseAdditionalCost { object });
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(game.state.players[player.other().index()].life, 18);
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);

    activate(&mut game, twister, 1, None);
    passes(&mut game);
    let incorrect = game.object_ref(untapped);
    reject(&mut game, Action::ChooseEffectObject { object: incorrect });
    let object = game.object_ref(tapped);
    act(&mut game, Action::ChooseEffectObject { object });
    assert_eq!(game.object_view(tapped).zone, Zone::Hand);
}
