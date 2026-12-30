//! Dominaria United card outcomes for the multicolor, artifact, and land lane.

use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const WHITE: Mana = [1, 0, 0, 0, 0, 0];
const BLUE: Mana = [0, 1, 0, 0, 0, 0];
const BLACK: Mana = [0, 0, 1, 0, 0, 0];
const RED: Mana = [0, 0, 0, 1, 0, 0];
const GREEN: Mana = [0, 0, 0, 0, 1, 0];
const COLORLESS: Mana = [0, 0, 0, 0, 0, 1];

fn tap(card: CardId, ability: u16, production: Mana) -> Action {
    Action::ActivateMana {
        card,
        ability,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production,
    }
}

fn indexed_twin(game: &mut Game, action: Action) {
    let actor = game.actor().unwrap();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let mut twin = game.clone();
    twin.apply_index(actor, twin.revision(), index).unwrap();
    act(game, action);
    assert_eq!(game.snapshot(), twin.snapshot());
}

#[test]
fn dmu_painlands_supply_both_printed_colors_as_damage_and_colorless_safely() {
    let player = Player::P0;
    for (name, colors) in [
        ("Adarkar Wastes", [WHITE, BLUE]),
        ("Caves of Koilos", [WHITE, BLACK]),
        ("Karplusan Forest", [RED, GREEN]),
        ("Shivan Reef", [BLUE, RED]),
        ("Sulfurous Springs", [BLACK, RED]),
        ("Yavimaya Coast", [BLUE, GREEN]),
    ] {
        let mut initial = scenario(player);
        let land = put(&mut initial, player, name, Zone::Hand);
        act(&mut initial, Action::PlayLand { card: land });
        assert!(!initial.object_view(land).tapped, "{name}");
        initial.state.players[player.index()].mana = [0; 6];
        let unsupported = [WHITE, BLUE, BLACK, RED, GREEN]
            .into_iter()
            .find(|color| !colors.contains(color))
            .unwrap();
        reject(&mut initial, tap(land, 1, unsupported));

        for (ability, production, life) in
            [(0, COLORLESS, 20), (1, colors[0], 19), (1, colors[1], 19)]
        {
            let mut game = initial.clone();
            indexed_twin(&mut game, tap(land, ability, production));
            assert_eq!(
                game.state.players[player.index()].mana,
                production,
                "{name}"
            );
            assert_eq!(game.state.players[player.index()].life, life, "{name}");
            assert!(game.object_view(land).tapped, "{name}");
        }
    }
}

#[test]
fn dmu_typed_duals_enter_tapped_and_supply_both_native_subtype_abilities() {
    let player = Player::P1;
    for (name, (first_type, first_color), (second_type, second_color)) in [
        ("Contaminated Aquifer", ("Island", BLUE), ("Swamp", BLACK)),
        ("Geothermal Bog", ("Swamp", BLACK), ("Mountain", RED)),
        ("Haunted Mire", ("Swamp", BLACK), ("Forest", GREEN)),
        ("Idyllic Beachfront", ("Plains", WHITE), ("Island", BLUE)),
        ("Molten Tributary", ("Island", BLUE), ("Mountain", RED)),
        ("Radiant Grove", ("Plains", WHITE), ("Forest", GREEN)),
        ("Sacred Peaks", ("Plains", WHITE), ("Mountain", RED)),
        ("Sunlit Marsh", ("Plains", WHITE), ("Swamp", BLACK)),
        ("Tangled Islet", ("Island", BLUE), ("Forest", GREEN)),
        ("Wooded Ridgeline", ("Mountain", RED), ("Forest", GREEN)),
    ] {
        let mut game = scenario(player);
        let land = put(&mut game, player, name, Zone::Hand);
        act(&mut game, Action::PlayLand { card: land });
        let view = game.object_view(land);
        assert!(
            view.tapped && view.has_subtype(first_type) && view.has_subtype(second_type),
            "{name}"
        );
        assert!(!view.card.is_basic_land(), "{name}");
        assert_eq!(
            game.stat_value(StatValue::ControllerDomain, view.reference, player),
            2
        );
        reject(&mut game, Action::TapMana { card: land });
        game.state.objects[land as usize].tapped = false;
        game.state.players[player.index()].mana = [0; 6];
        let mut first = game.clone();
        act(&mut first, Action::TapMana { card: land });
        assert_eq!(
            first.state.players[player.index()].mana,
            first_color,
            "{name}"
        );
        act(
            &mut game,
            Action::TapGrantedMana {
                card: land,
                grantor: view.reference,
                production: second_color,
            },
        );
        assert_eq!(
            game.state.players[player.index()].mana,
            second_color,
            "{name}"
        );
    }
}

#[test]
fn plaza_of_heroes_has_separate_restricted_live_color_and_protection_abilities() {
    let player = Player::P0;
    let mut base = scenario(player);
    let land = put(&mut base, player, "Plaza of Heroes", Zone::Hand);
    let hero = put(&mut base, player, "Hajar, Loyal Bodyguard", Zone::Hand);
    let nonlegend = put(&mut base, player, "Grizzly Bears", Zone::Hand);
    act(&mut base, Action::PlayLand { card: land });
    base.state.players[player.index()].mana = [0; 6];
    reject(&mut base, tap(land, 2, GREEN));
    let mut colorless = base.clone();
    act(&mut colorless, tap(land, 0, COLORLESS));
    assert_eq!(colorless.state.players[player.index()].mana, COLORLESS);

    let mut restricted = base.clone();
    restricted.state.players[player.index()].mana = RED;
    indexed_twin(&mut restricted, tap(land, 1, GREEN));
    assert_eq!(
        restricted.observe(player).mana_lots[0].restriction,
        ManaRestrictionView::LegendarySpell
    );
    reject(&mut restricted, Action::AnnounceCast { card: nonlegend });
    cast(&mut restricted, hero, None);
    settle(&mut restricted);
    assert!(restricted.on_battlefield(hero));

    base.move_object(hero, Zone::Battlefield);
    let mut live_colors = base.clone();
    reject(&mut live_colors, tap(land, 2, BLUE));
    act(&mut live_colors, tap(land, 2, GREEN));
    assert_eq!(live_colors.state.players[player.index()].mana, GREEN);
    assert!(live_colors.observe(player).mana_lots.is_empty());

    base.state.players[player.index()].mana = [0, 0, 0, 0, 0, 3];
    base.move_object(nonlegend, Zone::Battlefield);
    let protect = |target| Action::Activate {
        card: land,
        ability: 3,
        target: Some(Target::Card(target)),
        payment: [0, 0, 0, 0, 0, 3],
        counter_payment: Counters::default(),
    };
    reject(&mut base, protect(nonlegend));
    indexed_twin(&mut base, protect(hero));
    assert_eq!(base.object_view(land).zone, Zone::Exile);
    settle(&mut base);
    let both = Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE);
    assert!(base.keywords(hero).contains(both));
    base.finish_cleanup();
    assert!(!base.keywords(hero).contains(both));
}

#[test]
fn copied_portals_share_entry_recipes_and_named_counters_for_one_visit() {
    use rustmage_core::engine::ability_world::CharacteristicWorld;
    for n in [16usize, 192] {
        let p = Player::P0;
        let mut game = scenario(p);
        let mut portals = Vec::new();
        for i in 0..n {
            let id = put(&mut game, p.other(), "Thran Portal", Zone::Battlefield);
            let object = game.object_ref(id);
            let recipe = CopyRecipe::new(game.state.objects[id as usize].card);
            game.set_copy_recipe(object, recipe);
            let land = if i % 2 == 0 {
                BasicLandType::Swamp
            } else {
                BasicLandType::Island
            };
            let value = EntryChoiceValue::BasicLandType(land);
            game.set_entry_value(object, value);
            game.add_counter(id, CounterKind::Shield, 1);
            portals.push((object, recipe, value));
        }
        // Visiting every exact incarnation fits a few passes. Lending
        // the entire table to a helper per Portal does not.
        Game::limit_next_legality_check(128 + 48 * n);
        assert_eq!(
            game.check_work(|| game.choice_hint(|| {
                portals.iter().all(|&(object, recipe, value)| {
                    game.copy_recipe(object) == Some(recipe)
                        && CharacteristicWorld::raw_entry_value(&game, object) == Some(value)
                        && game.counter_count(object.card, CounterKind::Shield) == 1
                })
            })),
            Some(true),
            "{n} copied Portals"
        );
    }
}

#[test]
fn an_ordinary_tap_does_not_recheck_every_entry_choice_for_each_opposing_land() {
    use rustmage_core::engine::ability_world::TEST_ENTRY_READS;
    let player = Player::P0;
    for n in [16, 128] {
        let mut game = scenario(player);
        let forest = put(&mut game, player, "Forest", Zone::Battlefield);
        for _ in 0..n {
            let land = put(&mut game, player.other(), "Thran Portal", Zone::Battlefield);
            game.set_entry_value(
                game.object_ref(land),
                EntryChoiceValue::BasicLandType(BasicLandType::Swamp),
            );
        }
        TEST_ENTRY_READS.set(0);
        act(&mut game, Action::TapMana { card: forest });
        let work = TEST_ENTRY_READS.replace(0);
        assert!(work <= 32 * n, "{n} Portals caused {work} entry rows");
        assert!(game.object_view(forest).tapped);
    }
}

#[test]
fn thran_portal_retains_gate_and_its_chosen_basic_type_with_life_as_a_cost() {
    let player = Player::P1;
    let mut game = scenario(player);
    put(&mut game, player, "Forest", Zone::Battlefield);
    put(&mut game, player, "Mountain", Zone::Battlefield);
    put(&mut game, player.other(), "Island", Zone::Battlefield);
    let land = put(&mut game, player, "Thran Portal", Zone::Hand);
    act(&mut game, Action::PlayLand { card: land });
    indexed_twin(
        &mut game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::BasicLandType(BasicLandType::Swamp),
        },
    );
    let view = game.object_view(land);
    assert!(view.has_subtype("Gate") && view.has_subtype("Swamp"));
    assert!(!view.tapped && !view.card.is_basic_land());
    assert_eq!(
        game.stat_value(StatValue::ControllerDomain, view.reference, player),
        3
    );
    game.state.players[player.index()].mana = [0; 6];
    reject(&mut game, Action::TapMana { card: land });
    choose(
        &mut game,
        |a| matches!(a, Action::AnnounceMana { card, production, .. } if *card == land && *production == BLACK),
    );
    pay(&mut game);
    assert_eq!(game.state.players[player.index()].mana, BLACK);
    assert_eq!(game.state.players[player.index()].life, 19);
    assert!(game.object_view(land).tapped);

    game.state.land_played = false;
    let fourth = put(&mut game, player, "Thran Portal", Zone::Hand);
    act(&mut game, Action::PlayLand { card: fourth });
    act(
        &mut game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::BasicLandType(BasicLandType::Plains),
        },
    );
    assert!(game.object_view(fourth).tapped);
    assert!(game.has_subtype(fourth, "Plains"));
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn announce_ability(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn select_target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn cast_complete(game: &mut Game, name: &str) -> CardId {
    let actor = game.actor().unwrap();
    let card = put(game, actor, name, Zone::Hand);
    cast(game, card, None);
    settle(game);
    card
}

fn attack_with(game: &mut Game, creature: CardId) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(game, Action::Attack { card: creature });
    act(game, Action::FinishAttackers);
}

fn end_step(game: &mut Game) {
    game.begin_step(Step::End);
    game.give_priority();
    game.prepare_triggers();
}

#[test]
fn librarian_scry_and_sentinel_search_keep_the_unrevealed_choices_private() {
    let player = Player::P0;
    let mut game = scenario(player);
    let bottom = put(&mut game, player, "Opt", Zone::Library);
    let wall = put(&mut game, player, "Walking Bulwark", Zone::Library);
    let librarian = put(&mut game, player, "Automatic Librarian", Zone::Hand);
    cast(&mut game, librarian, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    assert_eq!(stats(&game, librarian), (3, 2));
    assert_eq!(
        game.observe(player).library_choice.unwrap().remaining.len(),
        2
    );
    assert!(game.observe(player.other()).library_choice.is_none());
    indexed_twin(
        &mut game,
        Action::ArrangeLibrary {
            card: bottom,
            destination: LibraryDestination::Bottom,
        },
    );
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: wall,
            destination: LibraryDestination::Top,
        },
    );
    assert_eq!(game.top_library_card(player), Some(wall));
    assert_eq!(game.state.players[player.index()].library[0], bottom);

    let sentinel = put(&mut game, player, "Shield-Wall Sentinel", Zone::Hand);
    cast(&mut game, sentinel, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    assert_eq!(stats(&game, sentinel), (1, 3));
    assert!(game.keywords(sentinel).contains(Keywords::DEFENDER));
    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    assert_eq!(declined.top_library_card(player), Some(wall));
    act(&mut game, Action::ChooseOptional { accept: true });
    assert!(game.observe(player.other()).search_choice.is_none());
    reject(&mut game, Action::ChooseSearch { card: bottom });
    act(&mut game, Action::ChooseSearch { card: wall });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    assert_eq!(game.object_view(wall).zone, Zone::Hand);
    assert!(
        game.observe(player.other())
            .known_hand
            .contains(&game.object_ref(wall))
    );
}

#[test]
fn golden_argosy_crews_then_blinks_the_exact_contributor_until_end_step() {
    let player = Player::P0;
    let mut game = scenario(player);
    let argosy = put(&mut game, player, "Golden Argosy", Zone::Battlefield);
    let pilot = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let passenger = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let before = game.object_ref(pilot);
    assert!(!game.object_view(argosy).is_creature());
    act(&mut game, announce_ability(argosy, 0));
    reject(&mut game, Action::FinishCrew);
    act(&mut game, Action::ChooseCrewer { object: before });
    act(&mut game, Action::FinishCrew);
    settle(&mut game);
    assert_eq!(stats(&game, argosy), (3, 6));
    assert!(game.object_view(pilot).tapped);
    attack_with(&mut game, argosy);
    settle(&mut game);
    assert_eq!(game.object_view(pilot).zone, Zone::Exile);
    assert!(game.on_battlefield(passenger));
    end_step(&mut game);
    settle(&mut game);
    assert!(game.on_battlefield(pilot) && game.object_view(pilot).tapped);
    assert_eq!(game.object_view(pilot).controller, player);
    assert_ne!(game.object_ref(pilot), before);
}

#[test]
fn heirloom_and_axe_equip_for_two_and_only_heirloom_rewards_legendary() {
    let player = Player::P0;
    for (name, toughness, conditional) in [
        ("Marauder's Axe", 0, false),
        ("Vanquisher's Axe", 0, false),
        ("Hero's Heirloom", 1, true),
    ] {
        let mut game = scenario(player);
        let equipment = cast_complete(&mut game, name);
        let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let legend = put(
            &mut game,
            player,
            "Hajar, Loyal Bodyguard",
            Zone::Battlefield,
        );
        let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let keywords = Keywords::HASTE.union(Keywords::TRAMPLE);
        for (recipient, base, qualifies) in [(bear, (2, 2), false), (legend, (3, 3), conditional)] {
            game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 1];
            reject(&mut game, announce_ability(equipment, 0));
            game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 2];
            act(&mut game, announce_ability(equipment, 0));
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(enemy),
                },
            );
            select_target(&mut game, Target::Card(recipient));
            pay(&mut game);
            settle(&mut game);
            assert_eq!(game.state.players[player.index()].mana, [0; 6]);
            assert_eq!(
                stats(&game, recipient),
                (base.0 + 2, base.1 + toughness),
                "{name}"
            );
            assert_eq!(
                game.keywords(recipient).contains(keywords),
                qualifies,
                "{name}"
            );
        }
        assert_eq!(stats(&game, bear), (2, 2));
        // Removing abilities from an unrelated creature must not switch off
        // either the base bonus or the additional legendary-creature grant.
        game.state.players[player.index()].mana = BLUE;
        let aura = put(&mut game, player, "Witness Protection", Zone::Hand);
        cast(&mut game, aura, Some(Target::Card(enemy)));
        settle(&mut game);
        assert_eq!(stats(&game, enemy), (1, 1));
        assert_eq!(stats(&game, legend), (5, 3 + toughness), "{name}");
        assert_eq!(
            game.keywords(legend).contains(keywords),
            conditional,
            "{name}"
        );
    }
}

#[test]
fn inscribed_tablet_reveals_before_moving_a_land_or_drawing_after_the_bottom() {
    let player = Player::P0;
    for hit in [false, true] {
        let mut game = scenario(player);
        let tablet = cast_complete(&mut game, "Inscribed Tablet");
        let next = put(&mut game, player, "Forest", Zone::Library);
        for _ in 0..4 {
            put(&mut game, player, "Opt", Zone::Library);
        }
        let top = put(
            &mut game,
            player,
            if hit { "Mountain" } else { "Shock" },
            Zone::Library,
        );
        act(&mut game, announce_ability(tablet, 0));
        pay(&mut game);
        assert_eq!(game.object_view(tablet).zone, Zone::Graveyard);
        pass_pair(&mut game);
        let reveal = game.observe(player.other()).library_selection.unwrap();
        assert!(reveal.public);
        assert_eq!(reveal.remaining.len(), 5);
        if hit {
            reject(&mut game, Action::SelectLibrary { card: next });
            act(&mut game, Action::SelectLibrary { card: top });
        }
        if game
            .legal_actions()
            .contains(&Action::FinishLibrarySelection)
        {
            act(&mut game, Action::FinishLibrarySelection);
        }
        assert_eq!(
            game.object_view(if hit { top } else { next }).zone,
            Zone::Hand
        );
        assert_eq!(
            game.state.players[player.index()].cards_drawn_this_turn,
            u64::from(!hit)
        );
    }
}

#[test]
fn codex_discount_counts_types_instead_of_land_count() {
    let player = Player::P0;
    let mut game = scenario(player);
    let codex = cast_complete(&mut game, "Jodah's Codex");
    for name in ["Contaminated Aquifer", "Swamp"] {
        let land = put(&mut game, player, name, Zone::Battlefield);
        game.state.objects[land as usize].tapped = true;
    }
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 2];
    reject(&mut game, announce_ability(codex, 0));
    put(&mut game, player, "Sacred Peaks", Zone::Battlefield);
    put(&mut game, player, "Forest", Zone::Battlefield);
    game.state.players[player.index()].mana = [0; 6];
    act(&mut game, announce_ability(codex, 0));
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(codex).tapped);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

#[test]
fn sylex_stops_nonmana_life_payments_and_exiles_for_an_inclusive_nonland_sweep() {
    let player = Player::P0;
    let mut game = scenario(player);
    let sylex = cast_complete(&mut game, "Karn's Sylex");
    let staff = put(&mut game, player, "Staff of Compleation", Zone::Battlefield);
    let two = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let four = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    assert!(game.object_view(sylex).tapped);
    reject(&mut game, announce_ability(sylex, 0));
    reject(&mut game, announce_ability(staff, 3));
    act(&mut game, tap(staff, 1, BLACK));
    assert_eq!(game.state.players[player.index()].life, 18);
    game.state.objects[sylex as usize].tapped = false;
    act(&mut game, announce_ability(sylex, 0));
    act(&mut game, Action::ChooseX { value: 2 });
    pay(&mut game);
    assert_eq!(game.object_view(sylex).zone, Zone::Exile);
    settle(&mut game);
    assert_eq!(game.object_view(two).zone, Zone::Graveyard);
    assert!(game.on_battlefield(four) && game.on_battlefield(land));
}

#[test]
fn meteorite_and_lotus_produce_choice_and_fixed_bundle_respectively() {
    let player = Player::P0;
    let mut game = scenario(player);
    let meteorite = put(&mut game, player, "Meteorite", Zone::Hand);
    cast(&mut game, meteorite, None);
    pass_pair(&mut game);
    select_target(&mut game, Target::Player(player.other()));
    settle(&mut game);
    assert_eq!(game.state.players[player.other().index()].life, 18);
    game.state.players[player.index()].mana = [0; 6];
    reject(&mut game, tap(meteorite, 0, COLORLESS));
    act(&mut game, tap(meteorite, 0, RED));
    assert_eq!(game.state.players[player.index()].mana, RED);

    game.state.players[player.index()].mana = [8; 6];
    let lotus = cast_complete(&mut game, "Timeless Lotus");
    let bundle = [1, 1, 1, 1, 1, 0];
    assert!(game.object_view(lotus).tapped);
    reject(&mut game, tap(lotus, 0, bundle));
    game.state.objects[lotus as usize].tapped = false;
    game.state.players[player.index()].mana = [0; 6];
    reject(&mut game, tap(lotus, 0, GREEN));
    act(&mut game, tap(lotus, 0, bundle));
    assert_eq!(game.state.players[player.index()].mana, bundle);
}

#[test]
fn relic_uses_an_exact_legend_and_manaworker_runs_once_each_turn() {
    let player = Player::P0;
    let mut game = scenario(player);
    let relic = cast_complete(&mut game, "Relic of Legends");
    let worker = cast_complete(&mut game, "Salvaged Manaworker");
    assert_eq!(stats(&game, worker), (1, 3));
    let hero = put(
        &mut game,
        player,
        "Hajar, Loyal Bodyguard",
        Zone::Battlefield,
    );
    game.state.objects[hero as usize].summoning_sick = true;
    game.state.players[player.index()].mana = [0; 6];
    act(&mut game, tap(relic, 0, GREEN));
    act(
        &mut game,
        Action::AnnounceMana {
            card: relic,
            ability: 1,
            counter_payment: Counters::default(),
            production: RED,
        },
    );
    let ordinary = game.object_ref(worker);
    reject(&mut game, Action::ChooseAdditionalCost { object: ordinary });
    let exact = game.object_ref(hero);
    indexed_twin(&mut game, Action::ChooseAdditionalCost { object: exact });
    pay(&mut game);
    if matches!(game.state.pending, Pending::EffectMana { .. }) {
        act(&mut game, Action::ChooseMana { production: RED });
    }
    assert!(game.object_view(hero).tapped);
    assert_eq!(game.state.players[player.index()].mana, [0, 0, 0, 1, 1, 0]);
    let convert = |payment| Action::ActivateMana {
        card: worker,
        ability: 0,
        payment,
        counter_payment: Counters::default(),
        production: WHITE,
    };
    act(&mut game, convert(RED));
    reject(&mut game, convert(GREEN));
    game.clear_step_mana(false, false);
    game.begin_turn();
    let mountain = put(&mut game, player, "Mountain", Zone::Battlefield);
    act(&mut game, Action::TapMana { card: mountain });
    act(&mut game, convert(RED));
    assert_eq!(game.state.players[player.index()].mana, WHITE);
}

#[test]
fn bulwark_preserves_defender_but_grants_an_attack_exception_and_toughness_damage() {
    let player = Player::P0;
    let mut game = scenario(player);
    let bulwark = cast_complete(&mut game, "Walking Bulwark");
    let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    assert!(game.object_view(bulwark).summoning_sick);
    assert!(!game.can_declare_attacker(player, bulwark));
    act(&mut game, announce_ability(bulwark, 0));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );
    select_target(&mut game, Target::Card(bulwark));
    pay(&mut game);
    settle(&mut game);
    assert!(
        game.keywords(bulwark)
            .contains(Keywords::HASTE.union(Keywords::DEFENDER))
    );
    assert_eq!(stats(&game, bulwark), (0, 3));
    assert!(game.can_declare_attacker(player, bulwark));
    assert_eq!(
        game.combat_assignment_amount(bulwark, game.keywords(bulwark)),
        3
    );
    game.finish_cleanup();
    assert!(game.keywords(bulwark).contains(Keywords::DEFENDER));
    assert!(!game.can_declare_attacker(player, bulwark));
}

#[test]
fn weatherlight_changes_at_four_and_switches_from_scry_to_draw_at_seven() {
    let player = Player::P0;
    let mut game = scenario(player);
    let ship = cast_complete(&mut game, "Weatherlight Compleated");
    let first = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    game.add_counter(ship, CounterKind::Phyresis, 3);
    assert!(!game.object_view(ship).is_creature());
    game.move_object(enemy, Zone::Graveyard);
    game.prepare_triggers();
    assert!(game.state.stack.is_empty());
    game.move_object(first, Zone::Graveyard);
    game.prepare_triggers();
    pass_pair(&mut game);
    assert_eq!(game.counter_count(ship, CounterKind::Phyresis), 4);
    assert!(game.object_view(ship).is_creature());
    assert!(game.has_subtype(ship, "Vehicle") && game.has_subtype(ship, "Phyrexian"));
    assert!(game.keywords(ship).contains(Keywords::FLYING));
    assert_eq!(stats(&game, ship), (5, 5));
    let top = game.top_library_card(player).unwrap();
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Top,
        },
    );
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
    game.add_counter(ship, CounterKind::Phyresis, 2);
    game.move_object(second, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.counter_count(ship, CounterKind::Phyresis), 7);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

#[test]
fn cosmic_epiphany_draws_for_own_spell_cards_already_in_the_graveyard() {
    let player = Player::P1;
    let mut game = scenario(player);
    put(&mut game, player, "Opt", Zone::Graveyard);
    put(&mut game, player, "Sleight of Hand", Zone::Graveyard);
    put(&mut game, player, "Bear Cub", Zone::Graveyard);
    put(&mut game, player.other(), "Shock", Zone::Graveyard);
    let spell = cast_complete(&mut game, "Cosmic Epiphany");
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
}

#[test]
fn pitlord_links_an_exact_other_creature_and_sacrifices_it_on_departure() {
    let player = Player::P1;
    let mut game = scenario(player);
    let pitlord = put(&mut game, player, "Tyrannical Pitlord", Zone::Hand);
    let chosen = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    cast(&mut game, pitlord, None);
    pass_pair(&mut game);
    let select = |game: &Game, creature| Action::ChooseEntryValue {
        value: EntryChoiceValue::Object(game.object_ref(creature)),
    };
    let ineligible = select(&game, enemy);
    reject(&mut game, ineligible);
    let action = select(&game, chosen);
    indexed_twin(&mut game, action);
    settle(&mut game);
    assert_eq!(stats(&game, pitlord), (6, 6));
    assert!(
        game.keywords(pitlord)
            .contains(Keywords::FLYING.union(Keywords::TRAMPLE))
    );
    assert_eq!(stats(&game, chosen), (5, 5));
    assert!(game.keywords(chosen).contains(Keywords::FLYING));
    game.move_object(pitlord, Zone::Exile);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.object_view(chosen).zone, Zone::Graveyard);
    assert!(game.on_battlefield(enemy));
}

#[test]
fn ragefire_hellkite_chooses_another_creature_before_gaining_double_strike() {
    let player = Player::P0;
    let mut game = scenario(player);
    let dragon = put(&mut game, player, "Ragefire Hellkite", Zone::Battlefield);
    let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    assert_eq!(stats(&game, dragon), (5, 3));
    assert!(game.keywords(dragon).contains(Keywords::FLYING));
    attack_with(&mut game, dragon);
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineEffectPayment);
    assert!(decline.on_battlefield(bear));
    assert!(!decline.keywords(dragon).contains(Keywords::DOUBLE_STRIKE));
    let self_payment = game.object_ref(dragon);
    reject(
        &mut game,
        Action::Sacrifice {
            object: self_payment,
        },
    );
    let payment = game.object_ref(bear);
    act(&mut game, Action::Sacrifice { object: payment });
    assert_eq!(game.object_view(bear).zone, Zone::Graveyard);
    assert!(game.keywords(dragon).contains(Keywords::DOUBLE_STRIKE));
}

#[test]
fn briar_hydra_uses_live_domain_for_the_combat_damage_trigger() {
    let player = Player::P0;
    let mut game = scenario(player);
    let hydra = put(&mut game, player, "Briar Hydra", Zone::Battlefield);
    let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    put(&mut game, player, "Tangled Islet", Zone::Battlefield);
    assert_eq!(stats(&game, hydra), (6, 6));
    assert!(game.keywords(hydra).contains(Keywords::TRAMPLE));
    let damage = DamageEvent {
        source: game.damage_source(hydra),
        target: Target::Player(player.other()),
        amount: 1,
        combat: false,
        preventable: true,
    };
    let mut noncombat = game.clone();
    noncombat.apply_damage_batch(&[damage]);
    noncombat.prepare_triggers();
    assert!(noncombat.state.stack.is_empty());
    game.apply_damage_batch(&[DamageEvent {
        combat: true,
        ..damage
    }]);
    game.prepare_triggers();
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    select_target(&mut game, Target::Card(bear));
    put(&mut game, player, "Mountain", Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.counter_count(bear, CounterKind::PlusOne), 3);
}

fn tokens(game: &Game, player: Player, subtype: &str) -> Vec<CardId> {
    game.controlled_token_ids(player)
        .filter(|&id| game.has_subtype(id, subtype))
        .collect()
}

fn additional_cost(game: &mut Game, card: CardId) {
    let object = game.object_ref(card);
    act(game, Action::ChooseAdditionalCost { object });
}

fn combat_hit(game: &mut Game, source: CardId, recipient: Target, amount: i128) {
    let source = game.damage_source(source);
    game.apply_damage_batch(&[DamageEvent {
        source,
        target: recipient,
        amount,
        combat: true,
        preventable: true,
    }]);
    assert!(!game.advance_replacements(false));
    game.prepare_triggers();
}

#[test]
fn jodah_boosts_live_legends_and_preserves_the_declined_lesser_spell_in_exile() {
    let player = Player::P0;
    let mut game = scenario(player);
    let jodah = cast_complete(&mut game, "Jodah, the Unifier");
    let other = put(
        &mut game,
        player,
        "Loran of the Third Path",
        Zone::Battlefield,
    );
    let nonlegend = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    assert_eq!(stats(&game, jodah), (7, 7));
    assert_eq!(stats(&game, other), (4, 3));
    assert_eq!(stats(&game, nonlegend), (2, 2));
    let hit = put(&mut game, player, "Hajar, Loyal Bodyguard", Zone::Library);
    let land = put(&mut game, player, "Three Tree City", Zone::Library);
    let skip = put(&mut game, player, "Llanowar Elves", Zone::Library);
    let spell = put(&mut game, player, "Timeless Lotus", Zone::Hand);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    let offer = game.observe(player).resolution_free_casts.unwrap();
    assert_eq!(offer.remaining, [game.object_ref(hit)]);
    indexed_twin(&mut game, Action::FinishResolutionCasts);
    settle(&mut game);
    assert_eq!(game.object_view(hit).zone, Zone::Exile);
    assert!(game.state.players[player.index()].library[..2].contains(&land));
    assert!(game.state.players[player.index()].library[..2].contains(&skip));
    assert_eq!(stats(&game, jodah), (7, 7));
}

#[test]
fn darien_and_allenal_make_an_extra_soldier_and_protect_only_existing_creature_tokens() {
    let player = Player::P0;
    let mut game = scenario(player);
    let queen = put(&mut game, player, "Queen Allenal of Ruadach", Zone::Hand);
    let king = put(&mut game, player, "King Darien XLVIII", Zone::Battlefield);
    let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    assert_eq!(stats(&game, queen), (2, 2));
    assert_eq!(stats(&game, king), (2, 3));
    assert_eq!(stats(&game, bear), (3, 3));
    cast(&mut game, queen, None);
    settle(&mut game);
    assert_eq!(stats(&game, queen), (4, 4));
    act(&mut game, announce_ability(king, 0));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(king, CounterKind::PlusOne), 1);
    let soldiers = tokens(&game, player, "Soldier");
    assert_eq!(soldiers.len(), 2);
    assert_eq!(stats(&game, queen), (6, 6));
    for &soldier in &soldiers {
        assert_eq!(stats(&game, soldier), (2, 2));
        assert_eq!(game.object_view(soldier).colors, 1);
    }
    act(&mut game, announce_ability(king, 1));
    pay(&mut game);
    settle(&mut game);
    let protection = Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE);
    assert_eq!(game.object_view(king).zone, Zone::Graveyard);
    assert_eq!(stats(&game, bear), (2, 2));
    assert!(!game.keywords(bear).contains(protection));
    for soldier in soldiers {
        assert!(game.keywords(soldier).contains(protection));
    }
}

#[test]
fn lagomos_creates_a_temporary_elemental_and_tutors_only_after_five_deaths() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(
        &mut game,
        player,
        "Lagomos, Hand of Hatred",
        Zone::Battlefield,
    );
    let tutor = announce_ability(source, 0);
    for i in 0..5 {
        if i == 4 {
            reject(&mut game, tutor.clone());
        }
        let bear = put(
            &mut game,
            if i % 2 == 0 { player } else { player.other() },
            "Bear Cub",
            Zone::Battlefield,
        );
        game.move_object(bear, Zone::Graveyard);
    }
    let reserved = put(&mut game, player, "Opt", Zone::Library);
    let mut empty = game.clone();
    while let Some(card) = empty.top_library_card(player) {
        empty.move_object(card, Zone::Graveyard);
    }
    act(&mut empty, tutor.clone());
    pay(&mut empty);
    pass_pair(&mut empty);
    if empty.legal_actions().contains(&Action::FinishSearch) {
        act(&mut empty, Action::FinishSearch);
    }
    assert!(empty.object_view(source).tapped);
    assert!(empty.state.players[player.index()].library.is_empty());

    act(&mut game, tutor);
    pay(&mut game);
    pass_pair(&mut game);
    reject(&mut game, Action::FinishSearch);
    act(&mut game, Action::ChooseSearch { card: reserved });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    assert_eq!(game.object_view(reserved).zone, Zone::Hand);
    assert!(
        !game
            .observe(player.other())
            .known_hand
            .contains(&game.object_ref(reserved))
    );
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    game.prepare_triggers();
    settle(&mut game);
    let elemental = tokens(&game, player, "Elemental")[0];
    assert_eq!(stats(&game, elemental), (2, 1));
    assert!(
        game.keywords(elemental)
            .contains(Keywords::HASTE.union(Keywords::TRAMPLE))
    );
    end_step(&mut game);
    settle(&mut game);
    assert!(!game.on_battlefield(elemental));
}

#[test]
fn meria_taps_distinct_nontoken_artifacts_and_can_play_the_exiled_land() {
    let player = Player::P0;
    let mut game = scenario(player);
    let meria = put(
        &mut game,
        player,
        "Meria, Scholar of Antiquity",
        Zone::Battlefield,
    );
    let one = put(&mut game, player, "Vanquisher's Axe", Zone::Battlefield);
    let two = put(&mut game, player, "Automatic Librarian", Zone::Battlefield);
    let three = put(&mut game, player, "Hero's Heirloom", Zone::Battlefield);
    let clue = spawn(
        &mut game,
        player,
        Card::from_catalogue_id(5296),
        Zone::Battlefield,
    );
    let top = put(&mut game, player, "Forest", Zone::Library);
    game.state.players[player.index()].mana = [0; 6];
    act(
        &mut game,
        Action::AnnounceMana {
            card: meria,
            ability: 0,
            counter_payment: Counters::default(),
            production: GREEN,
        },
    );
    let forbidden = game.object_ref(clue);
    reject(
        &mut game,
        Action::ChooseAdditionalCost { object: forbidden },
    );
    additional_cost(&mut game, one);
    pay(&mut game);
    assert!(game.object_view(one).tapped && !game.object_view(meria).tapped);
    assert_eq!(game.state.players[player.index()].mana, GREEN);
    act(&mut game, announce_ability(meria, 1));
    additional_cost(&mut game, two);
    let repeated = game.object_ref(two);
    reject(&mut game, Action::ChooseAdditionalCost { object: repeated });
    additional_cost(&mut game, three);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(top).zone, Zone::Exile);
    act(&mut game, Action::PlayLand { card: top });
    assert!(game.on_battlefield(top));
}

#[test]
fn nael_looks_at_domain_privately_and_draws_only_at_five_types() {
    let player = Player::P0;
    for five in [false, true] {
        let mut game = scenario(player);
        let nael = put(
            &mut game,
            player,
            "Nael, Avizoa Aeronaut",
            Zone::Battlefield,
        );
        for land in ["Contaminated Aquifer", "Sacred Peaks"] {
            put(&mut game, player, land, Zone::Battlefield);
        }
        if five {
            put(&mut game, player, "Forest", Zone::Battlefield);
        }
        let selected = put(&mut game, player, "Opt", Zone::Library);
        let skipped = put(&mut game, player, "Shock", Zone::Library);
        assert!(game.keywords(nael).contains(Keywords::FLYING));
        combat_hit(&mut game, nael, Target::Player(player.other()), 2);
        pass_pair(&mut game);
        assert_eq!(
            game.observe(player)
                .library_selection
                .unwrap()
                .remaining
                .len(),
            if five { 5 } else { 4 }
        );
        assert!(game.observe(player.other()).library_selection.is_none());
        act(&mut game, Action::SelectLibrary { card: selected });
        if game
            .legal_actions()
            .contains(&Action::FinishLibrarySelection)
        {
            act(&mut game, Action::FinishLibrarySelection);
        }
        assert_eq!(
            game.object_view(selected).zone,
            if five { Zone::Hand } else { Zone::Library }
        );
        assert!(
            game.state.players[player.index()].library[..3].contains(&skipped)
                || (five && game.state.players[player.index()].library[..4].contains(&skipped))
        );
    }
}

#[test]
fn najal_allows_off_timing_sorceries_and_copies_the_next_spell_after_payment() {
    let player = Player::P0;
    let mut game = scenario(player);
    let najal = put(
        &mut game,
        player,
        "Najal, the Storm Runner",
        Zone::Battlefield,
    );
    let spell = put(&mut game, player, "Divination", Zone::Hand);
    let mut offturn = game.clone();
    offturn.state.active = player.other();
    assert!(
        offturn
            .legal_actions()
            .contains(&Action::AnnounceCast { card: spell })
    );
    offturn.move_object(najal, Zone::Graveyard);
    reject(&mut offturn, Action::AnnounceCast { card: spell });
    attack_with(&mut game, najal);
    pass_pair(&mut game);
    indexed_twin(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 2],
        },
    );
    cast(&mut game, spell, None);
    assert_eq!(game.state.stack.len(), 2);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 4);
}

#[test]
fn nemata_exiles_opponent_deaths_and_spends_one_then_two_saprolings() {
    let player = Player::P0;
    let mut game = scenario(player);
    let nemata = put(
        &mut game,
        player,
        "Nemata, Primeval Warden",
        Zone::Battlefield,
    );
    for _ in 0..3 {
        let bear = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        game.move_object(bear, Zone::Graveyard);
        game.give_priority();
        game.prepare_triggers();
        settle(&mut game);
        assert_eq!(game.object_view(bear).zone, Zone::Exile);
    }
    let material = tokens(&game, player, "Saproling");
    assert_eq!(material.len(), 3);
    assert!(game.keywords(nemata).contains(Keywords::REACH));
    act(&mut game, announce_ability(nemata, 0));
    additional_cost(&mut game, material[0]);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, nemata), (5, 6));
    act(&mut game, announce_ability(nemata, 1));
    for &token in &material[1..] {
        additional_cost(&mut game, token);
    }
    pay(&mut game);
    settle(&mut game);
    assert!(tokens(&game, player, "Saproling").is_empty());
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

#[test]
fn radha_grows_another_creature_and_zar_counts_only_those_strictly_below_domain() {
    let player = Player::P0;
    for radha in [true, false] {
        let mut game = scenario(player);
        let source = put(
            &mut game,
            player,
            if radha {
                "Radha, Coalition Warlord"
            } else {
                "Zar Ojanen, Scion of Efrava"
            },
            Zone::Battlefield,
        );
        let low = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let equal = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        put(&mut game, player, "Tangled Islet", Zone::Battlefield);
        attack_with(&mut game, source);
        if radha {
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(source),
                },
            );
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(enemy),
                },
            );
            select_target(&mut game, Target::Card(low));
        }
        put(&mut game, player, "Mountain", Zone::Battlefield);
        settle(&mut game);
        if radha {
            assert_eq!(stats(&game, low), (5, 5));
        } else {
            assert_eq!(game.counter_count(low, CounterKind::PlusOne), 1);
            assert_eq!(game.counter_count(equal, CounterKind::PlusOne), 0);
            assert_eq!(game.counter_count(source, CounterKind::PlusOne), 0);
        }
        assert_eq!(stats(&game, enemy), (2, 2));
    }
}

#[test]
fn raff_taps_two_untapped_creatures_to_draw_and_boosts_its_cohort() {
    let player = Player::P0;
    let mut game = scenario(player);
    let raff = put(
        &mut game,
        player,
        "Raff, Weatherlight Stalwart",
        Zone::Battlefield,
    );
    let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(player.other())));
    pass_pair(&mut game);
    let invalid = game.object_ref(enemy);
    reject(&mut game, Action::Sacrifice { object: invalid });
    for card in [raff, bear] {
        let object = game.object_ref(card);
        act(&mut game, Action::Sacrifice { object });
    }
    if game.legal_actions().contains(&Action::FinishEffectChoice) {
        act(&mut game, Action::FinishEffectChoice);
    }
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    assert!(game.object_view(raff).tapped && game.object_view(bear).tapped);
    settle(&mut game);
    act(&mut game, announce_ability(raff, 0));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, raff), (2, 4));
    assert_eq!(stats(&game, bear), (3, 3));
    assert!(game.keywords(bear).contains(Keywords::VIGILANCE));
    assert!(!game.keywords(enemy).contains(Keywords::VIGILANCE));
}

#[test]
fn ratadrabik_copies_another_legend_with_the_printed_token_exceptions() {
    let player = Player::P0;
    let mut game = scenario(player);
    let rat = put(&mut game, player, "Ratadrabik of Urborg", Zone::Battlefield);
    let hero = put(
        &mut game,
        player,
        "Hajar, Loyal Bodyguard",
        Zone::Battlefield,
    );
    let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    game.add_counter(hero, CounterKind::PlusOne, 4);
    game.move_object(bear, Zone::Graveyard);
    game.prepare_triggers();
    assert!(game.state.stack.is_empty());
    game.move_object(hero, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    let zombie = tokens(&game, player, "Zombie")[0];
    assert_eq!(stats(&game, zombie), (2, 2));
    assert!(
        game.has_subtype(zombie, "Human") && game.keywords(zombie).contains(Keywords::VIGILANCE)
    );
    assert_eq!(game.object_view(zombie).colors, 4 | 8 | 16);
    assert!(!game.object_view(zombie).is_legendary());
    assert_eq!(game.counter_count(zombie, CounterKind::PlusOne), 0);
    assert!(game.keywords(rat).contains(Keywords::VIGILANCE));
    game.move_object(rat, Zone::Graveyard);
    game.prepare_triggers();
    assert!(game.state.stack.is_empty());
    assert!(!game.keywords(zombie).contains(Keywords::VIGILANCE));
}

#[test]
fn rith_grants_numeric_ward_and_makes_a_dragon_only_after_excess_damage() {
    let player = Player::P0;
    let mut game = scenario(player);
    let rith = put(
        &mut game,
        player,
        "Rith, Liberated Primeval",
        Zone::Battlefield,
    );
    let other = put(&mut game, player, "Shivan Dragon", Zone::Battlefield);
    let bear = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let mut no_excess = game.clone();
    combat_hit(&mut no_excess, rith, Target::Card(bear), 2);
    end_step(&mut no_excess);
    assert!(no_excess.state.stack.is_empty());
    combat_hit(&mut game, rith, Target::Card(bear), 3);
    end_step(&mut game);
    settle(&mut game);
    let dragon = tokens(&game, player, "Dragon")[0];
    assert_eq!(stats(&game, dragon), (4, 4));
    assert!(game.keywords(rith).contains(Keywords::FLYING));
    assert!(game.keywords(dragon).contains(Keywords::FLYING));

    let mut opposed = scenario(player.other());
    let provider = put(
        &mut opposed,
        player,
        "Rith, Liberated Primeval",
        Zone::Battlefield,
    );
    let recipient = put(&mut opposed, player, "Shivan Dragon", Zone::Battlefield);
    for id in [provider, recipient] {
        let mut branch = opposed.clone();
        let bounce = put(&mut branch, player.other(), "Unsummon", Zone::Hand);
        cast(&mut branch, bounce, Some(Target::Card(id)));
        pass_pair(&mut branch);
        assert_eq!(
            branch
                .observe(player.other())
                .resolution_payment
                .unwrap()
                .cost
                .generic,
            2
        );
        act(&mut branch, Action::DeclineResolutionMana);
        settle(&mut branch);
        assert!(branch.on_battlefield(id));
    }
    assert!(game.on_battlefield(other));
}

#[test]
fn rivaz_produces_restricted_split_mana_and_grants_a_dies_trigger_to_a_graveyard_cast() {
    let player = Player::P0;
    let mut game = scenario(player);
    let rivaz = put(&mut game, player, "Rivaz of the Claw", Zone::Battlefield);
    let dragon = put(&mut game, player, "Shivan Dragon", Zone::Graveyard);
    let another = put(&mut game, player, "Shivan Dragon", Zone::Graveyard);
    let not_dragon = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    let route =
        |a: &Action, id| matches!(a, Action::AnnounceSourceGraveyard { card, .. } if *card == id);
    assert!(!game.legal_actions().iter().any(|a| route(a, not_dragon)));
    assert!(game.keywords(rivaz).contains(Keywords::MENACE));
    game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 3];
    let split = [0, 0, 0, 1, 1, 0];
    act(&mut game, tap(rivaz, 0, split));
    assert_eq!(
        game.observe(player).mana_lots[0].restriction,
        ManaRestrictionView::CreatureSpell(CreatureType::from_name("Dragon").unwrap())
    );
    choose(&mut game, |a| route(a, dragon));
    pay(&mut game);
    settle(&mut game);
    assert!(game.on_battlefield(dragon));
    assert!(!game.legal_actions().iter().any(|a| route(a, another)));
    game.move_object(dragon, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.object_view(dragon).zone, Zone::Exile);
}

fn choose_cost_clause(game: &mut Game, expected: CastCostClause) {
    let clauses = game
        .observe(game.actor().unwrap())
        .cast_costs
        .unwrap()
        .clauses;
    let clause = clauses
        .iter()
        .position(|row| row.clause == expected && !row.paid)
        .unwrap() as u16;
    act(game, Action::ChooseCastCost { clause });
}

#[test]
fn rona_pays_two_discards_only_from_graveyard_and_drains_on_cast() {
    let player = Player::P0;
    let mut game = scenario(player);
    let rona = put(
        &mut game,
        player,
        "Rona, Sheoldred's Faithful",
        Zone::Graveyard,
    );
    let first = put(&mut game, player, "Forest", Zone::Hand);
    let route = Action::AnnounceGraveyardAdditionalCosts { card: rona };
    reject(&mut game, route.clone());
    let second = put(&mut game, player, "Mountain", Zone::Hand);
    act(&mut game, route);
    act(&mut game, Action::BeginOrderedCosts);
    choose_cost_clause(&mut game, CastCostClause::Mana);
    pay(&mut game);
    choose_cost_clause(&mut game, CastCostClause::Additional);
    additional_cost(&mut game, first);
    additional_cost(&mut game, second);
    settle(&mut game);
    assert!(game.on_battlefield(rona));
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
    assert_eq!(game.object_view(second).zone, Zone::Graveyard);
    let opt = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, opt, None);
    pass_pair(&mut game);
    assert_eq!(game.state.players[player.other().index()].life, 19);
}

#[test]
fn rulik_privately_looks_then_deploys_a_land_or_makes_a_goblin() {
    let player = Player::P0;
    for land in [false, true] {
        let mut game = scenario(player);
        let rulik = put(
            &mut game,
            player,
            "Rulik Mons, Warren Chief",
            Zone::Battlefield,
        );
        let top = put(
            &mut game,
            player,
            if land { "Mountain" } else { "Opt" },
            Zone::Library,
        );
        assert!(game.keywords(rulik).contains(Keywords::MENACE));
        attack_with(&mut game, rulik);
        pass_pair(&mut game);
        assert_eq!(
            game.observe(player).library_selection.unwrap().remaining[0].id,
            top
        );
        assert!(game.observe(player.other()).library_selection.is_none());
        if land {
            act(&mut game, Action::SelectLibrary { card: top });
        }
        if game
            .legal_actions()
            .contains(&Action::FinishLibrarySelection)
        {
            act(&mut game, Action::FinishLibrarySelection);
        }
        if land {
            assert!(game.on_battlefield(top) && game.object_view(top).tapped);
        } else {
            assert_eq!(game.top_library_card(player), Some(top));
        }
        assert_eq!(tokens(&game, player, "Goblin").len(), usize::from(!land));
    }
}

#[test]
fn shanna_caps_the_chosen_end_step_payment_at_total_life_gained() {
    let player = Player::P1;
    let mut game = scenario(player);
    let shanna = put(
        &mut game,
        player,
        "Shanna, Purifying Blade",
        Zone::Battlefield,
    );
    assert!(game.keywords(shanna).contains(Keywords::LIFELINK));
    game.gain_life(player, 3);
    game.lose_life(player, 2);
    end_step(&mut game);
    pass_pair(&mut game);
    reject(&mut game, Action::ChooseX { value: 4 });
    indexed_twin(&mut game, Action::ChooseX { value: 3 });
    act(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 3],
        },
    );
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 3);
}

#[test]
fn sol_kanar_spends_each_mode_once_and_resets_when_returned_to_an_opponent() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(
        &mut game,
        player,
        "Sol'Kanar the Tainted",
        Zone::Battlefield,
    );
    let bear = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    end_step(&mut game);
    act(&mut game, Action::ChooseMode { mode: 0 });
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    end_step(&mut game);
    reject(&mut game, Action::ChooseMode { mode: 0 });
    act(&mut game, Action::ChooseMode { mode: 1 });
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 22);
    assert_eq!(game.state.players[player.other().index()].life, 18);
    end_step(&mut game);
    act(&mut game, Action::ChooseMode { mode: 2 });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(source),
        },
    );
    select_target(&mut game, Target::Card(bear));
    settle(&mut game);
    assert_eq!(game.object_view(bear).zone, Zone::Graveyard);
    end_step(&mut game);
    let original = game.object_ref(source);
    act(&mut game, Action::ChooseMode { mode: 3 });
    settle(&mut game);
    assert_ne!(game.object_ref(source), original);
    assert_eq!(game.object_view(source).controller, player.other());
    game.state.active = player.other();
    end_step(&mut game);
    assert!(
        game.legal_actions()
            .contains(&Action::ChooseMode { mode: 0 })
    );
}

#[test]
fn windgrace_recovers_a_foreign_land_and_has_three_separate_land_discard_costs() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Soul of Windgrace", Zone::Hand);
    let foreign = put(&mut game, player.other(), "Island", Zone::Graveyard);
    cast(&mut game, source, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    let land = game.object_ref(foreign);
    indexed_twin(&mut game, Action::SelectLand { object: land });
    let view = game.object_view(foreign);
    assert!(
        view.tapped
            && view.zone == Zone::Battlefield
            && view.owner == player.other()
            && view.controller == player
    );
    let nonland = put(&mut game, player, "Bear Cub", Zone::Hand);
    for (ability, payment) in [(0, GREEN), (1, [0, 0, 0, 1, 0, 1]), (2, [0, 0, 1, 0, 0, 2])] {
        game.state.players[player.index()].mana = payment;
        let discarded = put(&mut game, player, "Forest", Zone::Hand);
        act(&mut game, announce_ability(source, ability));
        let invalid = game.object_ref(nonland);
        reject(&mut game, Action::ChooseAdditionalCost { object: invalid });
        additional_cost(&mut game, discarded);
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(discarded).zone, Zone::Graveyard);
    }
    assert_eq!(game.state.players[player.index()].life, 23);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    assert!(
        game.keywords(source).contains(Keywords::INDESTRUCTIBLE) && game.object_view(source).tapped
    );
}

#[test]
fn stenn_reduces_the_chosen_spell_type_and_chooses_again_after_its_blink() {
    let player = Player::P0;
    let mut game = scenario(player);
    let stenn = put(&mut game, player, "Stenn, Paranoid Partisan", Zone::Hand);
    let sorcery = put(&mut game, player, "Divination", Zone::Hand);
    let artifact = put(&mut game, player, "Automatic Librarian", Zone::Hand);
    cast(&mut game, stenn, None);
    pass_pair(&mut game);
    let choice = |card_type| Action::ChooseEntryValue {
        value: EntryChoiceValue::CardType(card_type),
    };
    reject(&mut game, choice(NoncreatureCardType::Land));
    indexed_twin(&mut game, choice(NoncreatureCardType::Sorcery));
    game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 1];
    assert!(
        game.legal_actions()
            .contains(&Action::AnnounceCast { card: sorcery })
    );
    reject(&mut game, Action::AnnounceCast { card: artifact });
    game.state.players[player.index()].mana = [1, 1, 0, 0, 0, 1];
    act(&mut game, announce_ability(stenn, 0));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(stenn).zone, Zone::Exile);
    end_step(&mut game);
    pass_pair(&mut game);
    act(&mut game, choice(NoncreatureCardType::Artifact));
    assert!(game.on_battlefield(stenn));
    game.state.step = Step::Main2;
    game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 1];
    assert!(
        game.legal_actions()
            .contains(&Action::AnnounceCast { card: artifact })
    );
    reject(&mut game, Action::AnnounceCast { card: sorcery });
}

#[test]
fn tatyova_uses_the_seventh_land_and_keeps_the_land_elemental_beyond_cleanup() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(
        &mut game,
        player,
        "Tatyova, Steward of Tides",
        Zone::Battlefield,
    );
    let target = put(&mut game, player, "Island", Zone::Battlefield);
    for _ in 0..4 {
        put(&mut game, player, "Forest", Zone::Battlefield);
    }
    let sixth = put(&mut game, player, "Forest", Zone::Hand);
    act(&mut game, Action::PlayLand { card: sixth });
    assert!(game.state.stack.is_empty());
    game.state.land_played = false;
    let seventh = put(&mut game, player, "Forest", Zone::Hand);
    act(&mut game, Action::PlayLand { card: seventh });
    assert_eq!(game.object_view(source).power, 3);
    select_target(&mut game, Target::Card(target));
    settle(&mut game);
    assert_eq!(stats(&game, target), (3, 3));
    assert!(game.has_subtype(target, "Elemental") && game.has_subtype(target, "Island"));
    assert_eq!(game.current_kinds(target) & 3, 3);
    assert!(
        game.keywords(target)
            .contains(Keywords::HASTE.union(Keywords::FLYING))
    );
    game.finish_cleanup();
    assert!(game.object_view(target).is_creature());
    game.move_object(source, Zone::Graveyard);
    assert!(game.keywords(target).contains(Keywords::HASTE));
    assert!(!game.keywords(target).contains(Keywords::FLYING));
}

#[test]
fn tori_boosts_other_attacking_creatures_then_uses_each_color_independently() {
    let player = Player::P0;
    let mut game = scenario(player);
    let rider = put(
        &mut game,
        player,
        "Tori D'Avenant, Fury Rider",
        Zone::Battlefield,
    );
    let red = put(
        &mut game,
        player,
        "Hajar, Loyal Bodyguard",
        Zone::Battlefield,
    );
    let white = put(&mut game, player, "Healer's Hawk", Zone::Battlefield);
    let resting = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for card in [rider, red, white] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    settle(&mut game);
    assert!(
        game.keywords(rider)
            .contains(Keywords::VIGILANCE.union(Keywords::TRAMPLE))
    );
    assert_eq!(stats(&game, rider), (3, 3));
    assert_eq!(stats(&game, red), (4, 4));
    assert_eq!(stats(&game, white), (2, 2));
    assert_eq!(stats(&game, resting), (2, 2));
    assert!(game.object_view(red).tapped && game.keywords(red).contains(Keywords::TRAMPLE));
    assert!(!game.object_view(white).tapped && game.object_view(white).attacking);
    assert!(!game.keywords(white).contains(Keywords::TRAMPLE));
}

#[test]
fn tura_creates_one_white_soldier_per_instant_or_sorcery_cast() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(
        &mut game,
        player,
        "Tura Kennerüd, Skyknight",
        Zone::Battlefield,
    );
    assert!(game.keywords(source).contains(Keywords::FLYING));
    cast_complete(&mut game, "Bear Cub");
    assert!(tokens(&game, player, "Soldier").is_empty());
    let instant = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, instant, Some(Target::Player(player.other())));
    settle(&mut game);
    cast_complete(&mut game, "Divination");
    let soldiers = tokens(&game, player, "Soldier");
    assert_eq!(soldiers.len(), 2);
    for soldier in soldiers {
        assert_eq!(stats(&game, soldier), (1, 1));
        assert_eq!(game.object_view(soldier).colors, 1);
    }
}

#[test]
fn uurg_counts_lands_in_graveyard_surveils_and_accepts_only_a_land_sacrifice() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Uurg, Spawn of Turg", Zone::Hand);
    put(&mut game, player, "Forest", Zone::Graveyard);
    let sacrifice = put(&mut game, player, "Forest", Zone::Battlefield);
    let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let surveilled = put(&mut game, player, "Island", Zone::Library);
    assert_eq!(stats(&game, source), (1, 5));
    cast(&mut game, source, None);
    settle(&mut game);
    game.begin_step(Step::Upkeep);
    game.give_priority();
    game.prepare_triggers();
    pass_pair(&mut game);
    assert!(game.observe(player).library_choice.unwrap().surveil);
    assert!(game.observe(player.other()).library_choice.is_none());
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: surveilled,
            destination: LibraryDestination::Graveyard,
        },
    );
    assert_eq!(stats(&game, source), (2, 5));
    act(&mut game, announce_ability(source, 0));
    let invalid = game.object_ref(bear);
    reject(&mut game, Action::ChooseAdditionalCost { object: invalid });
    additional_cost(&mut game, sacrifice);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, source), (3, 5));
    assert_eq!(game.state.players[player.index()].life, 22);
}

#[test]
fn vohar_uses_the_discarded_card_kind_and_exiles_the_paid_graveyard_spell() {
    let player = Player::P0;
    let mut game = scenario(player);
    let vohar = put(
        &mut game,
        player,
        "Vohar, Vodalian Desecrator",
        Zone::Battlefield,
    );
    let opt = put(&mut game, player, "Opt", Zone::Hand);
    let land = put(&mut game, player, "Forest", Zone::Hand);
    act(&mut game, announce_ability(vohar, 0));
    pay(&mut game);
    pass_pair(&mut game);
    let mut skipped = game.clone();
    act(&mut skipped, Action::Discard { card: land });
    assert_eq!(skipped.state.players[player.index()].life, 20);
    act(&mut game, Action::Discard { card: opt });
    assert_eq!(game.state.players[player.index()].life, 21);
    assert_eq!(game.state.players[player.other().index()].life, 19);
    act(&mut game, announce_ability(vohar, 1));
    select_target(&mut game, Target::Card(opt));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(vohar).zone, Zone::Graveyard);
    choose(
        &mut game,
        |a| matches!(a, Action::AnnounceGraveyardPaid { object, .. } if object.card == opt),
    );
    pay(&mut game);
    pass_pair(&mut game);
    let top = game.top_library_card(player).unwrap();
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Top,
        },
    );
    assert_eq!(game.object_view(opt).zone, Zone::Exile);
}

#[test]
fn zur_animates_only_non_aura_enchantments_and_grants_three_live_keywords() {
    let player = Player::P0;
    let mut game = scenario(player);
    let zur = put(&mut game, player, "Zur, Eternal Schemer", Zone::Battlefield);
    let target = put(&mut game, player, "Impact Tremors", Zone::Battlefield);
    let opponent = put(
        &mut game,
        player.other(),
        "Impact Tremors",
        Zone::Battlefield,
    );
    let aura = put(&mut game, player, "Pacifism", Zone::Battlefield);
    let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    game.state.objects[aura as usize].attached_to = Some(game.object_ref(bear));
    assert!(game.keywords(zur).contains(Keywords::FLYING));
    act(&mut game, announce_ability(zur, 0));
    for card in [aura, opponent] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    select_target(&mut game, Target::Card(target));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, target), (2, 2));
    assert_eq!(game.current_kinds(target) & (1 | 32), 1 | 32);
    let keywords = Keywords::DEATHTOUCH
        .union(Keywords::LIFELINK)
        .union(Keywords::HEXPROOF);
    assert!(game.keywords(target).contains(keywords));
    game.finish_cleanup();
    game.move_object(zur, Zone::Graveyard);
    assert!(!game.keywords(target).contains(keywords));
    assert_eq!(stats(&game, target), (2, 2));
}

#[test]
fn herd_migration_creates_domain_beasts_or_discards_itself_to_fetch_and_gain_life() {
    let player = Player::P0;
    let mut game = scenario(player);
    let herd = put(&mut game, player, "Herd Migration", Zone::Hand);
    put(&mut game, player, "Contaminated Aquifer", Zone::Battlefield);
    put(&mut game, player, "Forest", Zone::Battlefield);
    let basic = put(&mut game, player, "Forest", Zone::Library);
    let dual = put(&mut game, player, "Tangled Islet", Zone::Library);
    let mut cast_it = game.clone();
    cast(&mut cast_it, herd, None);
    settle(&mut cast_it);
    let beasts = tokens(&cast_it, player, "Beast");
    assert_eq!(beasts.len(), 3);
    for token in beasts {
        assert_eq!(stats(&cast_it, token), (3, 3));
        assert_eq!(cast_it.object_view(token).colors, 16);
    }
    act(&mut game, announce_ability(herd, 0));
    pay(&mut game);
    assert_eq!(game.object_view(herd).zone, Zone::Graveyard);
    pass_pair(&mut game);
    reject(&mut game, Action::ChooseSearch { card: dual });
    act(&mut game, Action::ChooseSearch { card: basic });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    assert_eq!(game.object_view(basic).zone, Zone::Hand);
    assert!(
        game.observe(player.other())
            .known_hand
            .contains(&game.object_ref(basic))
    );
    assert_eq!(game.state.players[player.index()].life, 23);
}

#[test]
fn greenwidow_returns_at_the_domain_discount_and_exiles_instead_of_leaving_normally() {
    let player = Player::P0;
    let mut game = scenario(player);
    let spider = put(&mut game, player, "Llanowar Greenwidow", Zone::Graveyard);
    for name in ["Contaminated Aquifer", "Forest"] {
        let land = put(&mut game, player, name, Zone::Battlefield);
        game.state.objects[land as usize].tapped = true;
    }
    game.state.players[player.index()].mana = [0, 0, 0, 0, 1, 3];
    reject(&mut game, announce_ability(spider, 0));
    game.state.players[player.index()].mana[5] = 4;
    act(&mut game, announce_ability(spider, 0));
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(spider).tapped);
    assert_eq!(stats(&game, spider), (4, 3));
    assert!(
        game.keywords(spider)
            .contains(Keywords::REACH.union(Keywords::TRAMPLE))
    );
    game.move_object(spider, Zone::Hand);
    assert_eq!(game.object_view(spider).zone, Zone::Exile);
}

#[test]
fn quirion_grows_on_creature_casts_then_distributes_departure_counters_to_exact_targets() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Quirion Beastcaller", Zone::Battlefield);
    let first = cast_complete(&mut game, "Bear Cub");
    let second = cast_complete(&mut game, "Bear Cub");
    cast_complete(&mut game, "Divination");
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 2);
    game.move_object(source, Zone::Graveyard);
    game.prepare_triggers();
    for card in [first, second] {
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    assert!(matches!(game.state.pending, Pending::TargetAmount { .. }));
    for _ in 0..2 {
        act(&mut game, Action::AllocateTargetAmount { amount: 1 });
    }
    settle(&mut game);
    for card in [first, second] {
        assert_eq!(game.counter_count(card, CounterKind::PlusOne), 1);
    }
}

#[test]
fn slimefoot_survey_finds_typed_nonbasic_lands_then_looks_at_updated_domain() {
    let player = Player::P0;
    let mut game = scenario(player);
    let land = put(&mut game, player, "Three Tree City", Zone::Library);
    let one = put(&mut game, player, "Molten Tributary", Zone::Library);
    let two = put(&mut game, player, "Radiant Grove", Zone::Library);
    let spell = put(&mut game, player, "Slimefoot's Survey", Zone::Hand);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    reject(&mut game, Action::ChooseSearch { card: land });
    for card in [one, two] {
        act(&mut game, Action::ChooseSearch { card });
    }
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    for card in [one, two] {
        assert!(game.on_battlefield(card) && game.object_view(card).tapped);
    }
    let looked = game.observe(player).library_selection.unwrap();
    assert_eq!(looked.remaining.len(), 4);
    assert!(game.observe(player.other()).library_selection.is_none());
    let retain = looked.remaining[1].id;
    act(&mut game, Action::SelectLibrary { card: retain });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    assert_eq!(game.top_library_card(player), Some(retain));
}

#[test]
fn threats_undetected_keeps_the_search_hidden_until_an_opponent_assigns_two() {
    let player = Player::P1;
    let mut game = scenario(player);
    let found = ["Aegis Turtle", "Llanowar Elves", "Bear Cub", "Hill Giant"]
        .map(|name| put(&mut game, player, name, Zone::Library));
    let equal = put(&mut game, player, "Healer's Hawk", Zone::Library);
    let spell = put(&mut game, player, "Threats Undetected", Zone::Hand);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    for card in found {
        act(&mut game, Action::ChooseSearch { card });
        assert!(game.observe(player.other()).search_choice.is_none());
        if card == found[1] {
            reject(&mut game, Action::ChooseSearch { card: equal });
        }
    }
    act(&mut game, Action::FinishSearch);
    assert_eq!(game.actor(), Some(player.other()));
    assert_eq!(
        game.observe(player.other())
            .search_distribution
            .unwrap()
            .candidates
            .len(),
        4
    );
    for card in found[..2].iter().copied() {
        let object = game.object_ref(card);
        indexed_twin(&mut game, Action::ChooseSearchShuffle { object });
    }
    for card in &found[..2] {
        assert_eq!(game.object_view(*card).zone, Zone::Library);
    }
    for card in &found[2..] {
        assert_eq!(game.object_view(*card).zone, Zone::Hand);
        assert!(
            game.observe(player.other())
                .known_hand
                .contains(&game.object_ref(*card))
        );
    }
}

#[test]
fn urborg_lhurgoyf_mills_three_per_paid_kicker_before_its_cda_is_observed() {
    let player = Player::P0;
    let mut initial = scenario(player);
    let lhurgoyf = put(&mut initial, player, "Urborg Lhurgoyf", Zone::Hand);
    put(&mut initial, player, "Bear Cub", Zone::Graveyard);
    put(&mut initial, player.other(), "Bear Cub", Zone::Graveyard);
    for name in [
        "Forest", "Bear Cub", "Bear Cub", "Opt", "Bear Cub", "Bear Cub",
    ] {
        put(&mut initial, player, name, Zone::Library);
    }
    assert_eq!(stats(&initial, lhurgoyf), (1, 2));
    for slots in 0u8..=3 {
        let mut game = initial.clone();
        act(&mut game, Action::AnnounceCast { card: lhurgoyf });
        act(&mut game, Action::ChooseKickerCosts { slots });
        pay(&mut game);
        settle(&mut game);
        let kicks = slots.count_ones();
        assert_eq!(
            game.state.players[player.index()].cards_library_to_graveyard_this_turn,
            u64::from(kicks * 3)
        );
        assert_eq!(
            stats(&game, lhurgoyf),
            (1 + i128::from(kicks) * 2, 2 + i128::from(kicks) * 2)
        );
    }
}

fn read_ahead(game: &mut Game, saga: CardId, chapter: u16) {
    cast(game, saga, None);
    pass_pair(game);
    act(
        game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::Number(chapter),
        },
    );
}

#[test]
fn weatherseed_treaty_starts_at_each_chapter_with_the_correct_outcome() {
    let player = Player::P0;
    for chapter in 1..=3 {
        let mut game = scenario(player);
        let saga = put(&mut game, player, "The Weatherseed Treaty", Zone::Hand);
        let basic = put(&mut game, player, "Island", Zone::Library);
        let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        put(&mut game, player, "Radiant Grove", Zone::Battlefield);
        read_ahead(&mut game, saga, chapter);
        match chapter {
            1 => {
                pass_pair(&mut game);
                act(&mut game, Action::ChooseSearch { card: basic });
                if game.legal_actions().contains(&Action::FinishSearch) {
                    act(&mut game, Action::FinishSearch);
                }
                assert!(game.on_battlefield(basic) && game.object_view(basic).tapped);
                assert!(tokens(&game, player, "Saproling").is_empty());
            }
            2 => {
                settle(&mut game);
                assert_eq!(tokens(&game, player, "Saproling").len(), 1);
                assert_eq!(game.object_view(basic).zone, Zone::Library);
            }
            _ => {
                select_target(&mut game, Target::Card(bear));
                settle(&mut game);
                assert_eq!(stats(&game, bear), (4, 4));
                assert!(game.keywords(bear).contains(Keywords::TRAMPLE));
                assert_eq!(game.object_view(saga).zone, Zone::Graveyard);
                assert!(tokens(&game, player, "Saproling").is_empty());
            }
        }
    }
}

#[test]
fn world_spell_excludes_sagas_from_private_library_and_hand_choices() {
    let player = Player::P0;
    for chapter in 1..=3 {
        let mut game = scenario(player);
        let saga = put(&mut game, player, "The World Spell", Zone::Hand);
        let other = put(&mut game, player, "The Weatherseed Treaty", Zone::Library);
        let land = put(&mut game, player, "Forest", Zone::Library);
        let creature = put(&mut game, player, "Bear Cub", Zone::Library);
        if chapter == 3 {
            for card in [other, land, creature] {
                game.move_object(card, Zone::Hand);
            }
        }
        read_ahead(&mut game, saga, chapter);
        pass_pair(&mut game);
        if chapter < 3 {
            assert_eq!(
                game.observe(player)
                    .library_selection
                    .unwrap()
                    .remaining
                    .len(),
                7
            );
            assert!(game.observe(player.other()).library_selection.is_none());
            reject(&mut game, Action::SelectLibrary { card: other });
            act(&mut game, Action::SelectLibrary { card: land });
            if game
                .legal_actions()
                .contains(&Action::FinishLibrarySelection)
            {
                act(&mut game, Action::FinishLibrarySelection);
            }
            assert_eq!(game.object_view(land).zone, Zone::Hand);
            assert!(
                game.observe(player.other())
                    .known_hand
                    .contains(&game.object_ref(land))
            );
        } else {
            let invalid = game.object_ref(other);
            reject(
                &mut game,
                Action::ChooseHandCard {
                    object: Some(invalid),
                },
            );
            for card in [land, creature] {
                let object = game.object_ref(card);
                act(
                    &mut game,
                    Action::ChooseHandCard {
                        object: Some(object),
                    },
                );
            }
            if game
                .legal_actions()
                .contains(&Action::ChooseHandCard { object: None })
            {
                act(&mut game, Action::ChooseHandCard { object: None });
            }
            assert!(game.on_battlefield(land) && game.on_battlefield(creature));
            assert_eq!(game.object_view(other).zone, Zone::Hand);
            assert_eq!(game.object_view(saga).zone, Zone::Graveyard);
        }
    }
}
