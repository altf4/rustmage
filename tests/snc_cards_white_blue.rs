//! Play the authored white and blue Streets of New Capenna cards and reprints.

use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const CITIZEN: Card = Card::from_catalogue_id(7240);
const FISH: Card = Card::from_catalogue_id(7232);
const WIZARD: Card = Card::from_catalogue_id(7233);
const TREASURE: Card = Card::from_catalogue_id(5302);

fn resolve(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn pay_if_needed(game: &mut Game) {
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn pick_target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn declare(game: &mut Game, attackers: &[CardId]) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

fn tokens(game: &Game, player: Player, definition: Card) -> Vec<CardId> {
    game.controlled_token_ids(player)
        .filter(|&id| game.object_view(id).card == definition)
        .collect()
}

fn keep_scry(game: &mut Game, player: Player, card: CardId) {
    assert_eq!(
        game.observe(player).library_choice.unwrap().remaining.len(),
        1
    );
    assert!(game.observe(player.other()).library_choice.is_none());
    act(
        game,
        Action::ArrangeLibrary {
            card,
            destination: LibraryDestination::Top,
        },
    );
}

#[test]
fn observer_affinity_counts_citizens_including_tokens_and_keeps_white() {
    let player = Player::P0;
    let mut game = scenario(player);
    let observer = put(&mut game, player, "Angelic Observer", Zone::Hand);
    game.create_tokens(player, CITIZEN, 2, false);
    game.create_tokens(player.other(), CITIZEN, 1, false);
    put(&mut game, player, "Bear Cub", Zone::Battlefield);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 5];
    reject(&mut game, Action::AnnounceCast { card: observer });
    game.state.players[player.index()].mana = [1, 0, 0, 0, 0, 2];
    reject(&mut game, Action::AnnounceCast { card: observer });
    game.state.players[player.index()].mana[5] = 3;
    cast(&mut game, observer, None);
    settle(&mut game);
    assert!(game.keywords(observer).contains(Keywords::FLYING));
}

#[test]
fn backup_can_target_itself_and_alliance_counts_other_own_creatures() {
    let player = Player::P1;
    let mut game = scenario(player);
    let fencer = put(&mut game, player, "Celebrity Fencer", Zone::Hand);
    cast(&mut game, fencer, None);
    settle(&mut game);
    assert_eq!(game.counter_count(fencer, CounterKind::PlusOne), 0);

    let backup = put(&mut game, player, "Backup Agent", Zone::Hand);
    cast(&mut game, backup, None);
    resolve(&mut game);
    for _ in 0..4 {
        match game.state.pending {
            Pending::OrderTriggers { .. } => choose(&mut game, |action| {
                matches!(action, Action::PutTrigger { .. })
            }),
            Pending::Targets { .. } => pick_target(&mut game, Target::Card(backup)),
            Pending::Priority => break,
            _ => panic!("unexpected entry choice"),
        }
    }
    settle(&mut game);
    assert_eq!(game.counter_count(backup, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(fencer, CounterKind::PlusOne), 1);

    game.create_tokens(player.other(), CITIZEN, 1, false);
    assert!(game.state.pending_triggers.is_empty());
    game.create_tokens(player, CITIZEN, 2, false);
    assert_eq!(game.state.pending_triggers.len(), 2);
}

#[test]
fn brawlers_grant_one_choice_to_themselves_and_the_optional_other_creature() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Ballroom Brawlers", Zone::Battlefield);
    let ally = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let foe = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    declare(&mut game, &[source]);
    for card in [source, foe] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    let mut alone = game.clone();
    act(&mut alone, Action::FinishTargets);
    resolve(&mut alone);
    act(&mut alone, Action::ChooseKeyword { index: 0 });
    assert!(alone.keywords(source).contains(Keywords::FIRST_STRIKE));
    assert!(!alone.keywords(ally).contains(Keywords::FIRST_STRIKE));

    pick_target(&mut game, Target::Card(ally));
    resolve(&mut game);
    act(&mut game, Action::ChooseKeyword { index: 1 });
    assert!(game.keywords(source).contains(Keywords::LIFELINK));
    assert!(game.keywords(ally).contains(Keywords::LIFELINK));
    game.finish_cleanup();
    assert!(!game.keywords(source).contains(Keywords::LIFELINK));
}

#[test]
fn boon_places_a_shield_before_a_private_scry() {
    let player = Player::P0;
    let mut game = scenario(player);
    let target = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let top = put(&mut game, player, "Island", Zone::Library);
    let boon = put(&mut game, player, "Boon of Safety", Zone::Hand);
    cast(&mut game, boon, Some(Target::Card(target)));
    let mut stale = game.clone();
    stale.move_object(target, Zone::Exile);
    settle(&mut stale);
    assert!(stale.observe(player).library_choice.is_none());

    resolve(&mut game);
    assert_eq!(game.counter_count(target, CounterKind::Shield), 1);
    keep_scry(&mut game, player, top);
    assert_eq!(game.top_library_card(player), Some(top));
}

#[test]
fn the_two_hybrid_initiates_accept_both_colors_and_keep_only_temporary_changes() {
    let player = Player::P0;
    for (name, colors, generic, base, keywords) in [
        ("Brokers Initiate", [1, 4], 4, (0, 4), Keywords::NONE),
        ("Obscura Initiate", [0, 2], 1, (2, 2), Keywords::FLYING),
    ] {
        for (cost, color) in colors.into_iter().enumerate() {
            let mut game = scenario(player);
            let source = put(&mut game, player, name, Zone::Battlefield);
            game.add_counter(source, CounterKind::PlusOne, 1);
            game.state.players[player.index()].mana = [0; 6];
            game.state.players[player.index()].mana[5] = generic;
            reject(&mut game, activation(source, 0));
            game.state.players[player.index()].mana[color] = 1;
            act(&mut game, activation(source, 0));
            act(
                &mut game,
                Action::ChooseActivationCost {
                    cost: cost.try_into().unwrap(),
                },
            );
            pay(&mut game);
            settle(&mut game);
            assert!(game.keywords(source).contains(keywords));
            if name == "Brokers Initiate" {
                assert_eq!(stats(&game, source), (6, 6));
            } else {
                assert!(game.keywords(source).contains(Keywords::LIFELINK));
            }
            game.finish_cleanup();
            assert_eq!(stats(&game, source), (base.0 + 1, base.1 + 1));
            assert!(!game.keywords(source).contains(Keywords::LIFELINK));
        }
    }
}

#[test]
fn silence_pays_the_last_controller_while_depopulate_draws_once_per_player() {
    let player = Player::P0;
    let foe = player.other();
    let mut game = scenario(player);
    let permanent = put(&mut game, player, "Candy Trail", Zone::Battlefield);
    game.change_controller(game.object_ref(permanent), foe);
    let silence = put(&mut game, player, "Buy Your Silence", Zone::Hand);
    cast(&mut game, silence, Some(Target::Card(permanent)));
    settle(&mut game);
    assert_eq!(game.object_view(permanent).zone, Zone::Exile);
    assert_eq!(tokens(&game, foe, TREASURE).len(), 1);
    assert!(tokens(&game, player, TREASURE).is_empty());

    let mut game = scenario(player);
    game.create_tokens(player, CITIZEN, 2, false);
    let shielded = put(&mut game, foe, "Bear Cub", Zone::Battlefield);
    game.add_counter(shielded, CounterKind::Shield, 1);
    let depopulate = put(&mut game, player, "Depopulate", Zone::Hand);
    cast(&mut game, depopulate, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    assert_eq!(game.state.players[foe.index()].cards_drawn_this_turn, 0);
    assert!(tokens(&game, player, CITIZEN).is_empty());
    assert_eq!(game.object_view(shielded).zone, Zone::Battlefield);
    assert_eq!(game.counter_count(shielded, CounterKind::Shield), 0);
}

#[test]
fn shieldmate_and_protector_enter_with_shields_and_keep_their_own_timing() {
    let player = Player::P0;
    let mut game = scenario(player);
    let dapper = put(&mut game, player, "Dapper Shieldmate", Zone::Hand);
    cast(&mut game, dapper, None);
    settle(&mut game);
    assert_eq!(game.counter_count(dapper, CounterKind::Shield), 1);
    assert_eq!(stats(&game, dapper), (4, 2));

    game.state.active = player.other();
    game.begin_step(Step::Upkeep);
    game.state.priority = player;
    assert_eq!(stats(&game, dapper), (2, 2));
    let protector = put(&mut game, player, "Swooping Protector", Zone::Hand);
    cast(&mut game, protector, None);
    settle(&mut game);
    assert!(
        game.keywords(protector)
            .contains(Keywords::FLASH.union(Keywords::FLYING))
    );
    assert_eq!(game.counter_count(protector, CounterKind::Shield), 1);
}

#[test]
fn elspeth_uses_all_three_loyalty_modes_and_keeps_library_choices_private() {
    let player = Player::P0;
    let mut root = scenario(player);
    let elspeth = put(&mut root, player, "Elspeth Resplendent", Zone::Hand);
    let creature = put(
        &mut root,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    cast(&mut root, elspeth, None);
    settle(&mut root);
    assert_eq!(root.counter_count(elspeth, CounterKind::Loyalty), 5);

    let mut plus = root.clone();
    act(&mut plus, activation(elspeth, 0));
    pick_target(&mut plus, Target::Card(creature));
    pay_if_needed(&mut plus);
    resolve(&mut plus);
    act(
        &mut plus,
        Action::ChooseTargetCounterKindToPut {
            counter: CounterKind::Vigilance,
        },
    );
    assert_eq!(plus.counter_count(creature, CounterKind::PlusOne), 1);
    assert_eq!(plus.counter_count(creature, CounterKind::Vigilance), 1);
    assert_eq!(plus.counter_count(elspeth, CounterKind::Loyalty), 6);

    let mut minus = root.clone();
    let chosen = put(&mut minus, player, "Grizzly Bears", Zone::Library);
    let too_large = put(&mut minus, player, "Hill Giant", Zone::Library);
    act(&mut minus, activation(elspeth, 1));
    pay_if_needed(&mut minus);
    resolve(&mut minus);
    assert!(minus.observe(player.other()).library_selection.is_none());
    reject(&mut minus, Action::SelectLibrary { card: too_large });
    act(&mut minus, Action::SelectLibrary { card: chosen });
    act(&mut minus, Action::FinishLibrarySelection);
    assert_eq!(minus.object_view(chosen).zone, Zone::Battlefield);
    assert_eq!(minus.counter_count(chosen, CounterKind::Shield), 1);

    root.add_counter(elspeth, CounterKind::Loyalty, 2);
    act(&mut root, activation(elspeth, 2));
    pay_if_needed(&mut root);
    settle(&mut root);
    let angels = tokens(&root, player, Card::from_catalogue_id(5313));
    assert_eq!(angels.len(), 5);
    for angel in angels {
        assert_eq!(root.object_view(angel).colors, 1);
        assert!(root.object_view(angel).has_subtype("Angel"));
        assert_eq!(stats(&root, angel), (3, 3));
        assert!(root.keywords(angel).contains(Keywords::FLYING));
    }
}

#[test]
fn extraction_targets_a_small_own_corpse_and_releases_combat_when_control_breaks() {
    let player = Player::P0;
    let mut game = scenario(player);
    let returned = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
    let large = put(&mut game, player, "Hill Giant", Zone::Graveyard);
    let foreign = put(&mut game, player.other(), "Bear Cub", Zone::Graveyard);
    let source = put(&mut game, player, "Extraction Specialist", Zone::Hand);
    cast(&mut game, source, None);
    resolve(&mut game);
    for card in [large, foreign] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    pick_target(&mut game, Target::Card(returned));
    settle(&mut game);
    assert_eq!(game.object_view(returned).zone, Zone::Battlefield);
    assert!(game.keywords(source).contains(Keywords::LIFELINK));
    game.state.objects[returned as usize].summoning_sick = false;
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    reject(&mut game, Action::Attack { card: returned });
    let exact = game.object_ref(source);
    game.change_controller(exact, player.other());
    game.change_controller(exact, player);
    assert!(
        game.legal_actions()
            .contains(&Action::Attack { card: returned })
    );
}

#[test]
fn gathering_throng_may_find_multiple_exact_public_names() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Gathering Throng", Zone::Hand);
    let first = put(&mut game, player, "Gathering Throng", Zone::Library);
    let second = put(&mut game, player, "Gathering Throng", Zone::Library);
    let wrong = put(&mut game, player, "Swamp", Zone::Library);
    cast(&mut game, source, None);
    resolve(&mut game);
    resolve(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(decline.state.rng, game.state.rng);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert!(game.observe(player.other()).search_choice.is_none());
    reject(&mut game, Action::ChooseSearch { card: wrong });
    for card in [first, second] {
        act(&mut game, Action::ChooseSearch { card });
    }
    act(&mut game, Action::FinishSearch);
    for card in [first, second] {
        assert_eq!(game.object_view(card).zone, Zone::Hand);
        assert!(
            game.observe(player.other())
                .known_hand
                .iter()
                .any(|known| known.card == card)
        );
    }
}

#[test]
fn fountain_taps_and_uses_the_exact_tapped_creature_counts_for_all_three_results() {
    let player = Player::P0;
    for (ability, required, white) in [(0, 1, 1), (1, 2, 2), (2, 15, 5)] {
        let mut game = scenario(player);
        let fountain = put(&mut game, player, "Halo Fountain", Zone::Battlefield);
        let creatures: Vec<_> = (0..required)
            .map(|_| put(&mut game, player, "Bear Cub", Zone::Battlefield))
            .collect();
        game.state.players[player.index()].mana = [white, 0, 0, 0, 0, 0];
        for &creature in creatures.iter().take(required - 1) {
            game.state.objects[creature as usize].tapped = true;
        }
        reject(&mut game, activation(fountain, ability));
        game.state.objects[creatures[required - 1] as usize].tapped = true;
        act(&mut game, activation(fountain, ability));
        act(
            &mut game,
            Action::PayCosts {
                payment: [white, 0, 0, 0, 0, 0],
            },
        );
        for &creature in &creatures {
            let object = game.object_ref(creature);
            act(&mut game, Action::ChooseAdditionalCost { object });
        }
        assert!(game.object_view(fountain).tapped);
        assert!(creatures.iter().all(|&card| !game.object_view(card).tapped));
        settle(&mut game);
        match ability {
            0 => assert_eq!(tokens(&game, player, CITIZEN).len(), 1),
            1 => assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1),
            _ => assert_eq!(game.outcome(), Some(Outcome::Winner(player))),
        }
    }
}

#[test]
fn ransom_bars_combat_and_its_controller_draws_for_the_bearers_payment() {
    let player = Player::P0;
    let foe = player.other();
    let mut game = scenario(player);
    let creature = put(&mut game, foe, "Grizzly Bears", Zone::Battlefield);
    let aura = put(&mut game, player, "Hold for Ransom", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(creature)));
    settle(&mut game);
    let grantor = game.object_ref(aura);
    let release = Action::AnnounceAttachedAbility {
        grantor,
        ability: 0,
    };
    reject(&mut game, release.clone());
    game.state.active = foe;
    game.state.priority = foe;
    let mut attack = game.clone();
    attack.state.step = Step::Attackers;
    attack.state.pending = Pending::Attackers;
    reject(&mut attack, Action::Attack { card: creature });
    act(&mut game, release);
    assert_eq!(game.mana_payment_domain().unwrap().generic, 7);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(aura).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    assert_eq!(game.state.players[foe.index()].cards_drawn_this_turn, 0);
}

#[test]
fn crowbar_attaches_to_its_citizen_then_the_bearer_can_sacrifice_it() {
    let player = Player::P0;
    let mut game = scenario(player);
    let crowbar = put(&mut game, player, "Citizen's Crowbar", Zone::Hand);
    let enemy_artifact = put(&mut game, player.other(), "Candy Trail", Zone::Battlefield);
    let alternate_bearer = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    cast(&mut game, crowbar, None);
    settle(&mut game);
    let [citizen] = tokens(&game, player, CITIZEN).try_into().unwrap();
    assert_eq!(
        game.object_view(crowbar).attached_to,
        Some(game.object_ref(citizen))
    );
    assert_eq!(stats(&game, citizen), (2, 2));
    assert_eq!(game.object_view(citizen).colors, 17);
    assert!(game.object_view(citizen).has_subtype("Citizen"));
    let ability = Action::AnnounceAttachedAbility {
        grantor: game.object_ref(crowbar),
        ability: 1,
    };
    reject(&mut game, ability.clone());

    act(&mut game, activation(crowbar, 0));
    pick_target(&mut game, Target::Card(alternate_bearer));
    assert_eq!(game.mana_payment_domain().unwrap().generic, 2);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, citizen), (1, 1));
    assert_eq!(stats(&game, alternate_bearer), (3, 3));
    act(&mut game, ability);
    pick_target(&mut game, Target::Card(enemy_artifact));
    pay(&mut game);
    assert!(game.object_view(alternate_bearer).tapped);
    assert_eq!(game.object_view(crowbar).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(enemy_artifact).zone, Zone::Graveyard);
}

#[test]
fn giada_and_overseer_reprints_preserve_angel_mana_growth_and_entry_rewards() {
    let player = Player::P0;
    let mut game = scenario(player);
    let giada = put(&mut game, player, "Giada, Font of Hope", Zone::Battlefield);
    let first_angel = put(&mut game, player, "Serra Angel", Zone::Battlefield);
    let overseer = put(&mut game, player, "Inspiring Overseer", Zone::Hand);
    let non_angel = put(&mut game, player, "Extraction Specialist", Zone::Hand);
    assert!(
        game.keywords(giada)
            .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
    );
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 2];
    choose(
        &mut game,
        |action| matches!(action, Action::TapMana { card } | Action::ActivateMana { card, .. } if *card == giada),
    );
    reject(&mut game, Action::AnnounceCast { card: non_angel });
    cast(&mut game, overseer, None);
    settle(&mut game);
    assert_eq!(game.counter_count(first_angel, CounterKind::PlusOne), 0);
    assert_eq!(game.counter_count(overseer, CounterKind::PlusOne), 2);
    assert!(game.keywords(overseer).contains(Keywords::FLYING));
    assert_eq!(game.state.players[player.index()].life, 21);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

#[test]
fn virtuoso_connives_when_its_controller_targets_it_with_a_spell() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Illuminator Virtuoso", Zone::Battlefield);
    let discard = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    let your_spell = put(&mut game, player, "Refuse to Yield", Zone::Hand);
    let opposing_spell = put(&mut game, player.other(), "Refuse to Yield", Zone::Hand);
    assert!(game.keywords(source).contains(Keywords::DOUBLE_STRIKE));

    let mut opposing = game.clone();
    opposing.state.priority = player.other();
    cast(&mut opposing, opposing_spell, Some(Target::Card(source)));
    settle(&mut opposing);
    assert_eq!(
        opposing.state.players[player.index()].cards_drawn_this_turn,
        0
    );
    cast(&mut game, your_spell, Some(Target::Card(source)));
    resolve(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    act(&mut game, Action::Discard { card: discard });
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 1);
}

#[test]
fn kill_shot_and_knockout_blow_use_the_right_combat_targets_and_prices() {
    let player = Player::P0;
    let foe = player.other();
    let mut combat = scenario(foe);
    let red = put(&mut combat, foe, "Hill Giant", Zone::Battlefield);
    let green = put(&mut combat, foe, "Grizzly Bears", Zone::Battlefield);
    let idle = put(&mut combat, foe, "Bear Cub", Zone::Battlefield);
    let shot = put(&mut combat, player, "Kill Shot", Zone::Hand);
    let knockout = put(&mut combat, player, "Knockout Blow", Zone::Hand);
    declare(&mut combat, &[red, green]);
    combat.state.priority = player;

    let mut kill = combat.clone();
    act(&mut kill, Action::AnnounceCast { card: shot });
    reject(
        &mut kill,
        Action::ChooseTarget {
            target: Target::Card(idle),
        },
    );
    pick_target(&mut kill, Target::Card(green));
    pay(&mut kill);
    settle(&mut kill);
    assert_eq!(kill.object_view(green).zone, Zone::Graveyard);

    combat.state.players[player.index()].mana = [1, 0, 0, 0, 0, 0];
    act(&mut combat, Action::AnnounceCast { card: knockout });
    reject(
        &mut combat,
        Action::ChooseTarget {
            target: Target::Card(green),
        },
    );
    pick_target(&mut combat, Target::Card(red));
    pay(&mut combat);
    settle(&mut combat);
    assert_eq!(combat.object_view(red).zone, Zone::Graveyard);
    assert_eq!(combat.state.players[player.index()].life, 22);
}

#[test]
fn attendant_creates_the_wizard_that_taxes_a_noncreature_spell() {
    let player = Player::P0;
    let foe = player.other();
    let mut game = scenario(player);
    let attendant = put(&mut game, player, "Mage's Attendant", Zone::Hand);
    cast(&mut game, attendant, None);
    settle(&mut game);
    let [wizard] = tokens(&game, player, WIZARD).try_into().unwrap();
    assert!(game.object_view(wizard).has_subtype("Wizard"));
    assert_eq!(game.object_view(wizard).colors, 2);
    assert_eq!(stats(&game, wizard), (1, 1));
    let spell = put(&mut game, foe, "Opt", Zone::Hand);
    game.state.priority = foe;
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    act(&mut game, activation(wizard, 0));
    pick_target(&mut game, Target::Spell(spell));
    assert_eq!(game.mana_payment_domain().unwrap().generic, 1);
    pay(&mut game);
    assert!(!game.on_battlefield(wizard));
    resolve(&mut game);
    act(&mut game, Action::DeclineResolutionMana);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(game.state.players[foe.index()].cards_drawn_this_turn, 0);
}

#[test]
fn limousine_crews_for_two_and_switches_exact_exile_cohorts_when_it_attacks() {
    let player = Player::P0;
    let foe = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Mysterious Limousine", Zone::Hand);
    let crew = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let first = put(&mut game, foe, "Bear Cub", Zone::Battlefield);
    let next = put(&mut game, foe, "Hill Giant", Zone::Battlefield);
    cast(&mut game, source, None);
    resolve(&mut game);
    pick_target(&mut game, Target::Card(first));
    settle(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Exile);
    assert!(!game.object_view(source).is_creature());
    act(&mut game, activation(source, 0));
    let object = game.object_ref(crew);
    act(&mut game, Action::ChooseCrewer { object });
    act(&mut game, Action::FinishCrew);
    settle(&mut game);
    assert_eq!(stats(&game, source), (4, 4));
    assert!(game.object_view(crew).tapped);
    game.state.objects[source as usize].summoning_sick = false;
    declare(&mut game, &[source]);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(source),
        },
    );
    pick_target(&mut game, Target::Card(next));
    settle(&mut game);
    assert_eq!(game.object_view(first).controller, foe);
    assert_eq!(game.object_view(first).zone, Zone::Battlefield);
    assert_eq!(game.object_view(next).zone, Zone::Exile);
    game.move_object(source, Zone::Graveyard);
    assert_eq!(game.object_view(next).zone, Zone::Battlefield);
}

#[test]
fn patch_up_enforces_its_joint_budget_and_returns_surviving_targets() {
    let player = Player::P0;
    let mut game = scenario(player);
    let small = put(&mut game, player, "Llanowar Elves", Zone::Graveyard);
    let bear = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
    let large = put(&mut game, player, "Inspiring Overseer", Zone::Graveyard);
    let foe = put(&mut game, player.other(), "Bear Cub", Zone::Graveyard);
    let patch = put(&mut game, player, "Patch Up", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: patch });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(small),
        },
    );
    for card in [large, foe] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    pick_target(&mut game, Target::Card(bear));
    pay(&mut game);
    let mut stale = game.clone();
    stale.move_object(bear, Zone::Exile);
    settle(&mut stale);
    assert_eq!(stale.object_view(bear).zone, Zone::Exile);
    assert_eq!(stale.object_view(small).zone, Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.object_view(bear).zone, Zone::Battlefield);
    assert_eq!(game.object_view(small).zone, Zone::Battlefield);
}

fn choose_hideaway(game: &mut Game, player: Player, hidden: CardId) {
    assert_eq!(
        game.observe(player)
            .library_selection
            .unwrap()
            .remaining
            .len(),
        5
    );
    assert!(game.observe(player.other()).library_selection.is_none());
    act(game, Action::SelectLibrary { card: hidden });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(game, Action::FinishLibrarySelection);
    }
    assert_eq!(game.object_view(hidden).zone, Zone::Exile);
    assert!(!game.can_view_hideaway(player.other(), game.object_ref(hidden)));
}

fn cast_hidden(game: &mut Game, hidden: CardId) {
    let object = game.object_ref(hidden);
    act(
        game,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    pay_if_needed(game);
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(game, Action::FinishResolutionCasts);
    }
}

#[test]
fn rabble_rousing_uses_the_declaration_size_and_checks_ten_after_token_entry() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Rabble Rousing", Zone::Hand);
    let hidden = put(&mut game, player, "Grizzly Bears", Zone::Library);
    cast(&mut game, source, None);
    resolve(&mut game);
    resolve(&mut game);
    choose_hideaway(&mut game, player, hidden);

    let attackers: Vec<_> = (0..9)
        .map(|_| put(&mut game, player, "Bear Cub", Zone::Battlefield))
        .collect();
    declare(&mut game, &attackers[..2]);
    let mut below = game.clone();
    below.move_object(attackers[0], Zone::Exile);
    below.move_object(attackers[2], Zone::Exile);
    settle(&mut below);
    assert_eq!(tokens(&below, player, CITIZEN).len(), 2);
    assert_eq!(below.object_view(hidden).zone, Zone::Exile);
    game.move_object(attackers[0], Zone::Exile);
    resolve(&mut game);
    assert_eq!(tokens(&game, player, CITIZEN).len(), 2);
    cast_hidden(&mut game, hidden);
    settle(&mut game);
    assert_eq!(game.object_view(hidden).zone, Zone::Battlefield);
}

#[test]
fn guidance_reuses_its_own_graveyard_permission_and_buffs_the_target() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Raffine's Guidance", Zone::Graveyard);
    let creature = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let route = Action::AnnounceGraveyardAdditionalCosts { card: source };
    game.state.players[player.index()].mana = [1, 0, 0, 0, 0, 1];
    reject(&mut game, Action::AnnounceCast { card: source });
    reject(&mut game, route.clone());
    game.state.players[player.index()].mana[5] = 4;
    for _ in 0..2 {
        act(&mut game, route.clone());
        pick_target(&mut game, Target::Card(creature));
        assert_eq!(game.mana_payment_domain().unwrap().generic, 2);
        pay(&mut game);
        settle(&mut game);
        assert_eq!(stats(&game, creature), (3, 3));
        game.move_object(source, Zone::Graveyard);
        game.state.players[player.index()].mana[0] = 1;
    }
}

#[test]
fn entry_connivers_draw_then_discard_and_only_nonlands_grow_the_source() {
    let player = Player::P1;
    for (name, flash, flying) in [
        ("Raffine's Informant", false, false),
        ("Echo Inspector", false, true),
        ("Psionic Snoop", true, false),
    ] {
        let mut game = scenario(player);
        if flash {
            game.begin_step(Step::Upkeep);
        }
        let spell = put(&mut game, player, "Grizzly Bears", Zone::Hand);
        let land = put(&mut game, player, "Island", Zone::Hand);
        let source = put(&mut game, player, name, Zone::Hand);
        cast(&mut game, source, None);
        resolve(&mut game);
        assert_eq!(game.keywords(source).contains(Keywords::FLYING), flying);
        assert_eq!(game.keywords(source).contains(Keywords::FLASH), flash);
        resolve(&mut game);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
        let mut land_branch = game.clone();
        act(&mut land_branch, Action::Discard { card: land });
        act(&mut game, Action::Discard { card: spell });
        assert_eq!(land_branch.counter_count(source, CounterKind::PlusOne), 0);
        assert_eq!(game.counter_count(source, CounterKind::PlusOne), 1);
    }
}

#[test]
fn yield_can_consume_stun_and_revelation_reads_any_counter_after_casting() {
    let player = Player::P0;
    let mut game = scenario(player);
    let creature = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let yield_spell = put(&mut game, player, "Refuse to Yield", Zone::Hand);
    game.state.objects[creature as usize].tapped = true;
    game.add_counter(creature, CounterKind::Stun, 1);
    cast(&mut game, yield_spell, Some(Target::Card(creature)));
    settle(&mut game);
    assert!(game.object_view(creature).tapped);
    assert_eq!(game.counter_count(creature, CounterKind::Stun), 0);
    assert_eq!(stats(&game, creature), (4, 9));
    game.finish_cleanup();
    assert_eq!(stats(&game, creature), (2, 2));

    let mut game = scenario(player);
    let creature = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let revelation = put(&mut game, player, "Revelation of Power", Zone::Hand);
    cast(&mut game, revelation, Some(Target::Card(creature)));
    let mut none = game.clone();
    settle(&mut none);
    assert_eq!(stats(&none, creature), (4, 4));
    assert!(!none.keywords(creature).contains(Keywords::FLYING));
    game.add_counter(creature, CounterKind::Shield, 1);
    settle(&mut game);
    assert_eq!(stats(&game, creature), (4, 4));
    assert!(
        game.keywords(creature)
            .contains(Keywords::FLYING.union(Keywords::LIFELINK))
    );
}

#[test]
fn rumor_gatherer_scries_first_and_third_and_draws_on_the_second_resolution() {
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Rumor Gatherer", Zone::Battlefield);
    for entry in 1..=3 {
        let card = put(&mut game, player, "Bear Cub", Zone::Hand);
        let top = game.top_library_card(player).unwrap();
        cast(&mut game, card, None);
        resolve(&mut game);
        resolve(&mut game);
        if entry == 2 {
            assert_eq!(game.object_view(top).zone, Zone::Hand);
            assert!(game.observe(player).library_choice.is_none());
        } else {
            keep_scry(&mut game, player, top);
        }
    }
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

#[test]
fn warden_enters_with_two_shields_and_its_nontargeted_payment_gates_both_rewards() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Sanctuary Warden", Zone::Hand);
    cast(&mut game, source, None);
    resolve(&mut game);
    assert!(game.keywords(source).contains(Keywords::FLYING));
    assert_eq!(game.counter_count(source, CounterKind::Shield), 2);
    resolve(&mut game);
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineEffectPayment);
    assert_eq!(
        declined.state.players[player.index()].cards_drawn_this_turn,
        0
    );
    assert!(tokens(&declined, player, CITIZEN).is_empty());
    let object = game.object_ref(source);
    act(
        &mut game,
        Action::ChooseCreatureCounterCost {
            object,
            counter: CounterKind::Shield,
        },
    );
    assert_eq!(game.counter_count(source, CounterKind::Shield), 1);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    assert_eq!(tokens(&game, player, CITIZEN).len(), 1);
    game.state.objects[source as usize].summoning_sick = false;
    declare(&mut game, &[source]);
    resolve(&mut game);
    act(
        &mut game,
        Action::ChooseCreatureCounterCost {
            object,
            counter: CounterKind::Shield,
        },
    );
    assert_eq!(game.counter_count(source, CounterKind::Shield), 0);
    assert_eq!(tokens(&game, player, CITIZEN).len(), 2);
}

#[test]
fn sky_crier_gives_one_draw_each_and_server_counts_only_other_own_creatures() {
    let player = Player::P0;
    let mut game = scenario(player);
    let crier = put(&mut game, player, "Sky Crier", Zone::Battlefield);
    let server = put(&mut game, player, "Speakeasy Server", Zone::Hand);
    put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    cast(&mut game, server, None);
    settle(&mut game);
    assert!(game.keywords(server).contains(Keywords::FLYING));
    assert!(
        game.keywords(crier)
            .contains(Keywords::FLYING.union(Keywords::LIFELINK))
    );
    assert_eq!(game.state.players[player.index()].life, 21);
    act(&mut game, activation(crier, 0));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(player),
        },
    );
    pick_target(&mut game, Target::Player(player.other()));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    assert_eq!(
        game.state.players[player.other().index()].cards_drawn_this_turn,
        1
    );
}

#[test]
fn arbiter_loots_on_entry_and_attack_and_freezes_distinct_graveyard_values() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "All-Seeing Arbiter", Zone::Hand);
    let foe = put(&mut game, player.other(), "Serra Angel", Zone::Battlefield);
    let own = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let prior = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    let duplicate = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    let land = put(&mut game, player, "Forest", Zone::Hand);
    cast(&mut game, source, None);
    resolve(&mut game);
    assert!(game.keywords(source).contains(Keywords::FLYING));
    resolve(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
    act(&mut game, Action::Discard { card: duplicate });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(own),
        },
    );
    pick_target(&mut game, Target::Card(foe));
    settle(&mut game);
    assert_eq!(stats(&game, foe), (3, 4));
    game.move_object(prior, Zone::Exile);
    game.move_object(duplicate, Zone::Exile);
    assert_eq!(stats(&game, foe), (3, 4));

    game.state.objects[source as usize].summoning_sick = false;
    declare(&mut game, &[source]);
    resolve(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 4);
    act(&mut game, Action::Discard { card: land });
    pick_target(&mut game, Target::Card(foe));
    settle(&mut game);
    assert_eq!(stats(&game, foe), (2, 4));
    game.expire_next_turn_stats(player);
    assert_eq!(stats(&game, foe), (4, 4));
}

#[test]
fn bruiser_keeps_defender_but_a_veterans_shield_can_supply_its_second_counter() {
    let player = Player::P0;
    let mut game = scenario(player);
    let bruiser = put(&mut game, player, "Backstreet Bruiser", Zone::Battlefield);
    let veteran = put(&mut game, player, "Brokers Veteran", Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let ground = put(&mut game, player, "Forest", Zone::Battlefield);
    game.add_counter(ground, CounterKind::Charge, 4);
    game.add_counter(bruiser, CounterKind::PlusOne, 1);
    let mut before = game.clone();
    before.state.step = Step::Attackers;
    before.state.pending = Pending::Attackers;
    reject(&mut before, Action::Attack { card: bruiser });

    game.move_object(veteran, Zone::Graveyard);
    game.prepare_triggers();
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    pick_target(&mut game, Target::Card(bruiser));
    settle(&mut game);
    assert_eq!(game.counter_count(bruiser, CounterKind::Shield), 1);
    assert!(game.keywords(bruiser).contains(Keywords::DEFENDER));
    declare(&mut game, &[bruiser]);
    assert!(game.object_view(bruiser).tapped);
}

#[test]
fn case_the_joint_draws_then_privately_remembers_both_live_tops() {
    let player = Player::P1;
    let foe = player.other();
    let mut game = scenario(player);
    let [own_top, first, second] =
        ["Island", "Mountain", "Plains"].map(|name| put(&mut game, player, name, Zone::Library));
    let foe_top = put(&mut game, foe, "Swamp", Zone::Library);
    let spell = put(&mut game, player, "Case the Joint", Zone::Hand);
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    let snapshot = game.snapshot();
    let mut indexed = game.clone();
    let index = indexed
        .legal_actions()
        .iter()
        .position(|action| *action == Action::Pass)
        .unwrap();
    indexed.apply_index(foe, game.revision(), index).unwrap();
    act(&mut game, Action::Pass);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&snapshot).unwrap();
    assert!(
        indexed
            .observe(player)
            .known_library_top
            .iter()
            .all(Option::is_none)
    );
    for card in [first, second] {
        assert_eq!(game.object_view(card).zone, Zone::Hand);
    }
    let view = game.observe(player);
    assert_eq!(
        view.known_library_top[player.index()].unwrap().object,
        game.object_ref(own_top)
    );
    assert_eq!(
        game.visible_library_top(player, foe),
        Some(game.object_ref(foe_top))
    );
    assert_eq!(game.visible_library_top(foe, foe), None);
    let seen = view.known_library_top[foe.index()].unwrap();
    assert_eq!(
        (seen.object, seen.card),
        (RevealedLibraryCard::FACE_ONLY, Card::Swamp)
    );
    assert!(
        game.observe(foe)
            .known_library_top
            .iter()
            .all(Option::is_none)
    );
}

fn cast_with_casualty(
    game: &mut Game,
    spell: CardId,
    target: Option<Target>,
    threshold: u16,
    payer: Option<CardId>,
) {
    act(game, Action::AnnounceCast { card: spell });
    assert_eq!(
        game.observe(game.actor().unwrap()).casualty_declarations[0]
            .grant
            .minimum,
        threshold
    );
    act(
        game,
        Action::ChooseCasualty {
            pay: payer.is_some(),
        },
    );
    if let Some(target) = target {
        pick_target(game, target);
    }
    pay(game);
    if let Some(payer) = payer {
        let choice = game
            .observe(game.actor().unwrap())
            .cast_costs
            .unwrap()
            .clauses
            .iter()
            .position(|row| matches!(row.clause, CastCostClause::Casualty(_)) && !row.paid)
            .unwrap();
        act(
            game,
            Action::ChooseCastCost {
                clause: choice.try_into().unwrap(),
            },
        );
        let object = game.object_ref(payer);
        act(game, Action::PayCasualty { object });
    }
}

fn create_casualty_copy(game: &mut Game, new_target: Option<Target>) -> u64 {
    resolve(game);
    if matches!(game.state.pending, Pending::Retarget { .. }) {
        if let Some(target) = new_target {
            act(game, Action::SetStackTarget { index: 0, target });
        }
        act(game, Action::FinishStackTargets);
    }
    let copy = game.state.stack.last().unwrap();
    assert!(copy.is_copy);
    copy.id
}

#[test]
fn cut_your_losses_mills_two_odd_libraries_and_its_copy_can_choose_another_player() {
    let player = Player::P0;
    let foe = player.other();
    let mut game = scenario(player);
    for owner in [player, foe] {
        put(&mut game, owner, "Island", Zone::Library);
    }
    let payer = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut game, player, "Cut Your Losses", Zone::Hand);
    cast_with_casualty(
        &mut game,
        spell,
        Some(Target::Player(player)),
        2,
        Some(payer),
    );
    create_casualty_copy(&mut game, Some(Target::Player(foe)));
    settle(&mut game);
    for owner in [player, foe] {
        assert_eq!(game.state.players[owner.index()].library.len(), 5);
    }
    assert_eq!(game.state.players[player.index()].spells_cast_this_turn, 1);
}

#[test]
fn stroke_checks_stack_value_and_offer_compensates_the_countered_noncreature() {
    let player = Player::P0;
    let foe = player.other();
    let mut game = scenario(foe);
    let big = put(&mut game, foe, "Hill Giant", Zone::Hand);
    let small = put(&mut game, foe, "Shock", Zone::Hand);
    let stroke = put(&mut game, player, "Disdainful Stroke", Zone::Hand);
    let offer = put(&mut game, player, "An Offer You Can't Refuse", Zone::Hand);
    cast(&mut game, big, None);
    cast(&mut game, small, Some(Target::Player(player)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::AnnounceCast { card: stroke });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Spell(small),
        },
    );
    pick_target(&mut game, Target::Spell(big));
    pay(&mut game);
    resolve(&mut game);
    assert_eq!(game.object_view(big).zone, Zone::Graveyard);
    if game.actor() != Some(player) {
        act(&mut game, Action::Pass);
    }
    cast(&mut game, offer, Some(Target::Spell(small)));
    settle(&mut game);
    assert_eq!(game.object_view(small).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].life, 20);
    assert_eq!(tokens(&game, foe, TREASURE).len(), 2);
}

#[test]
fn errant_copies_an_uncast_chat_and_each_copy_keeps_one_private_card() {
    let player = Player::P0;
    let mut game = scenario(player);
    let errant = put(&mut game, player, "Errant, Street Artist", Zone::Hand);
    game.begin_step(Step::Upkeep);
    cast(&mut game, errant, None);
    settle(&mut game);
    assert!(
        game.keywords(errant).contains(
            Keywords::FLASH
                .union(Keywords::DEFENDER)
                .union(Keywords::HASTE)
        )
    );
    let sacrifice = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
    let chat = put(&mut game, player, "A Little Chat", Zone::Hand);
    cast_with_casualty(&mut game, chat, None, 1, Some(sacrifice));
    let copy = create_casualty_copy(&mut game, None);
    act(&mut game, activation(errant, 0));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Spell(chat),
        },
    );
    pick_target(&mut game, Target::Stack(copy));
    assert_eq!(game.mana_payment_domain().unwrap().generic, 1);
    pay(&mut game);
    assert!(game.object_view(errant).tapped);
    resolve(&mut game);
    for _ in 0..3 {
        resolve(&mut game);
        let top = game.top_library_card(player).unwrap();
        assert!(game.observe(player.other()).library_selection.is_none());
        assert_eq!(
            game.observe(player)
                .library_selection
                .unwrap()
                .remaining
                .len(),
            2
        );
        act(&mut game, Action::SelectLibrary { card: top });
        if game
            .legal_actions()
            .contains(&Action::FinishLibrarySelection)
        {
            act(&mut game, Action::FinishLibrarySelection);
        }
        if game
            .legal_actions()
            .iter()
            .any(|action| matches!(action, Action::OrderLibraryBottom { .. }))
        {
            choose(&mut game, |action| {
                matches!(action, Action::OrderLibraryBottom { .. })
            });
        }
        assert_eq!(game.object_view(top).zone, Zone::Hand);
    }
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
    assert_eq!(game.state.players[player.index()].library.len(), 5);
}

#[test]
fn even_the_score_waives_blue_only_after_four_opponent_draws_and_still_pays_x() {
    let player = Player::P0;
    let foe = player.other();
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Even the Score", Zone::Hand);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 2];
    for _ in 0..4 {
        game.draw(player);
    }
    for _ in 0..3 {
        game.draw(foe);
    }
    reject(&mut game, Action::AnnounceCast { card: spell });
    game.draw(foe);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseX { value: 2 });
    assert_eq!(game.mana_payment_domain().unwrap().generic, 2);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 6);
}

#[test]
fn lackey_exiles_itself_only_in_its_main_phase_and_produces_the_fish() {
    let player = Player::P0;
    let mut game = scenario(player);
    let lackey = put(&mut game, player, "Expendable Lackey", Zone::Graveyard);
    let action = activation(lackey, 0);
    let mut upkeep = game.clone();
    upkeep.begin_step(Step::Upkeep);
    reject(&mut upkeep, action.clone());
    act(&mut game, action);
    pay(&mut game);
    assert_eq!(game.object_view(lackey).zone, Zone::Exile);
    settle(&mut game);
    let [fish] = tokens(&game, player, FISH).try_into().unwrap();
    assert_eq!(game.object_view(fish).colors, 2);
    assert!(game.object_view(fish).has_subtype("Fish"));
    assert_eq!(stats(&game, fish), (1, 1));
    assert!(game.keywords(fish).contains(Keywords::CANT_BE_BLOCKED));
}

#[test]
fn vandal_remembers_a_draw_before_entering_and_grifter_connives_for_three() {
    let player = Player::P1;
    let mut game = scenario(player);
    game.begin_step(Step::Upkeep);
    game.draw(player);
    let vandal = put(&mut game, player, "Faerie Vandal", Zone::Hand);
    cast(&mut game, vandal, None);
    settle(&mut game);
    assert!(
        game.keywords(vandal)
            .contains(Keywords::FLASH.union(Keywords::FLYING))
    );
    game.draw(player.other());
    assert!(game.state.pending_triggers.is_empty());
    game.draw(player);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.counter_count(vandal, CounterKind::PlusOne), 1);

    let grifter = put(&mut game, player, "Hypnotic Grifter", Zone::Battlefield);
    let discard = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    act(&mut game, activation(grifter, 0));
    assert_eq!(game.mana_payment_domain().unwrap().generic, 3);
    pay(&mut game);
    resolve(&mut game);
    act(&mut game, Action::Discard { card: discard });
    assert_eq!(game.counter_count(grifter, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(vandal, CounterKind::PlusOne), 1);
}

#[test]
fn ledger_shredder_counts_each_players_second_actual_cast_independently() {
    let player = Player::P0;
    let foe = player.other();
    let mut game = scenario(player);
    let shredder = put(&mut game, player, "Ledger Shredder", Zone::Battlefield);
    assert!(game.keywords(shredder).contains(Keywords::FLYING));
    for round in 0..2 {
        for caster in [player, foe] {
            let spell = put(&mut game, caster, "Shock", Zone::Hand);
            let discard = put(&mut game, player, "Hill Giant", Zone::Hand);
            game.state.priority = caster;
            cast(&mut game, spell, Some(Target::Player(caster.other())));
            if round == 1 {
                resolve(&mut game);
                assert_eq!(game.actor(), Some(player));
                act(&mut game, Action::Discard { card: discard });
            }
            settle(&mut game);
        }
        assert_eq!(
            game.counter_count(shredder, CounterKind::PlusOne),
            2 * round
        );
    }
}

#[test]
fn majestic_form_replaces_creature_subtypes_and_preserves_equipment_types() {
    let player = Player::P0;
    let mut game = scenario(player);
    let bow = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let bearer = put(&mut game, player, "Healer's Hawk", Zone::Battlefield);
    assert!(game.attach_equipment(game.object_ref(bow), game.object_ref(bearer)));
    let spell = put(&mut game, player, "Majestic Metamorphosis", Zone::Hand);
    game.add_counter(bow, CounterKind::PlusOne, 1);
    cast(&mut game, spell, Some(Target::Card(bow)));
    settle(&mut game);
    let animated = game.object_view(bow);
    assert!(animated.has_subtype("Equipment") && animated.has_subtype("Angel"));
    assert_eq!(animated.attached_to, None);
    assert_eq!(stats(&game, bow), (5, 5));
    assert!(game.keywords(bow).contains(Keywords::FLYING));
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    game.finish_cleanup();
    assert!(!game.object_view(bow).is_creature());
}

#[test]
fn make_disappear_collects_a_separate_two_mana_tax_for_original_and_copy() {
    let player = Player::P0;
    let foe = player.other();
    let mut game = scenario(foe);
    let spell = put(&mut game, foe, "Shock", Zone::Hand);
    let counter = put(&mut game, player, "Make Disappear", Zone::Hand);
    let payer = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
    cast(&mut game, spell, Some(Target::Player(player)));
    act(&mut game, Action::Pass);
    cast_with_casualty(
        &mut game,
        counter,
        Some(Target::Spell(spell)),
        1,
        Some(payer),
    );
    create_casualty_copy(&mut game, None);
    resolve(&mut game);
    assert_eq!(game.actor(), Some(foe));
    act(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 2],
        },
    );
    assert_eq!(game.object_view(spell).zone, Zone::Stack);
    resolve(&mut game);
    act(&mut game, Action::DeclineResolutionMana);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].life, 20);
}

#[test]
fn out_of_the_way_discounts_an_opponents_green_permanent_and_draws_after_the_bounce() {
    let player = Player::P0;
    let foe = player.other();
    let mut game = scenario(player);
    let green = put(&mut game, foe, "Grizzly Bears", Zone::Battlefield);
    let colorless = put(&mut game, foe, "Candy Trail", Zone::Battlefield);
    let own = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let land = put(&mut game, foe, "Forest", Zone::Battlefield);
    let spell = put(&mut game, player, "Out of the Way", Zone::Hand);
    game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 1];
    act(&mut game, Action::AnnounceCast { card: spell });
    for invalid in [colorless, own, land] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(invalid),
            },
        );
    }
    pick_target(&mut game, Target::Card(green));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(green).zone, Zone::Hand);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

#[test]
fn psychic_pickpocket_announces_its_optional_target_only_after_connive() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Psychic Pickpocket", Zone::Hand);
    let discard = put(&mut game, player, "Forest", Zone::Hand);
    let target = put(&mut game, player.other(), "Candy Trail", Zone::Battlefield);
    let land = put(&mut game, player.other(), "Island", Zone::Battlefield);
    cast(&mut game, source, None);
    resolve(&mut game);
    assert!(game.state.stack.last().unwrap().targets.is_empty());
    resolve(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    act(&mut game, Action::Discard { card: discard });
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 0);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    let mut declined = game.clone();
    act(&mut declined, Action::FinishTargets);
    settle(&mut declined);
    assert_eq!(declined.object_view(target).zone, Zone::Battlefield);
    pick_target(&mut game, Target::Card(target));
    settle(&mut game);
    assert_eq!(game.object_view(target).zone, Zone::Hand);
}

#[test]
fn public_enemy_requires_attacking_the_bearers_controller_and_draws_on_death() {
    let player = Player::P0;
    let foe = player.other();
    let mut game = scenario(player);
    let attacker = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let bearer = put(&mut game, foe, "Bear Cub", Zone::Battlefield);
    let aura = put(&mut game, player, "Public Enemy", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(bearer)));
    settle(&mut game);
    let mut attacks = game.clone();
    attacks.state.step = Step::Attackers;
    attacks.state.pending = Pending::Attackers;
    reject(&mut attacks, Action::FinishAttackers);
    act(&mut attacks, Action::Attack { card: attacker });
    act(&mut attacks, Action::FinishAttackers);

    game.move_object(bearer, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    assert_eq!(game.state.players[foe.index()].cards_drawn_this_turn, 0);
}

#[test]
fn reservoir_kraken_has_ward_and_an_opponent_can_tap_a_creature_for_a_fish() {
    let player = Player::P0;
    let foe = player.other();
    let mut game = scenario(player);
    let kraken = put(&mut game, player, "Reservoir Kraken", Zone::Battlefield);
    let creature = put(&mut game, foe, "Bear Cub", Zone::Battlefield);
    let shock = put(&mut game, foe, "Shock", Zone::Hand);
    assert!(game.keywords(kraken).contains(Keywords::TRAMPLE));
    let mut ward = game.clone();
    ward.state.priority = foe;
    cast(&mut ward, shock, Some(Target::Card(kraken)));
    resolve(&mut ward);
    assert_eq!(ward.actor(), Some(foe));
    reject(
        &mut ward,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 1],
        },
    );
    act(&mut ward, Action::DeclineResolutionMana);
    assert_eq!(ward.object_view(shock).zone, Zone::Graveyard);
    assert_eq!(ward.object_view(kraken).damage, 0);

    resolve(&mut game);
    assert_eq!(game.state.step, Step::BeginCombat);
    let mut tapped = game.clone();
    tapped.tap_objects_as(player, &[kraken]);
    settle(&mut tapped);
    assert!(tokens(&tapped, player, FISH).is_empty());
    resolve(&mut game);
    assert_eq!(game.actor(), Some(foe));
    let object = game.object_ref(creature);
    act(&mut game, Action::ChooseAdditionalCost { object });
    act(&mut game, Action::PayResolutionMana { payment: [0; 6] });
    settle(&mut game);
    assert!(game.object_view(creature).tapped && game.object_view(kraken).tapped);
    assert_eq!(tokens(&game, player, FISH).len(), 1);
}

#[test]
fn rooftop_taps_draws_and_expires_at_the_targets_next_controller_untap() {
    let player = Player::P0;
    let foe = player.other();
    let mut game = scenario(player);
    let target = put(&mut game, foe, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut game, player, "Rooftop Nuisance", Zone::Hand);
    cast_with_casualty(&mut game, spell, Some(Target::Card(target)), 1, None);
    settle(&mut game);
    assert!(game.object_view(target).tapped);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    assert_eq!(
        game.observe(player).next_controller_untap_locks,
        [game.object_ref(target)]
    );
    game.state.step = Step::End;
    resolve(&mut game);
    assert_eq!(game.state.active, foe);
    assert!(game.object_view(target).tapped);
    assert!(game.observe(player).next_controller_untap_locks.is_empty());
}

#[test]
fn run_out_of_town_leaves_top_or_bottom_to_the_owner_even_with_different_control() {
    let player = Player::P0;
    let foe = player.other();
    let mut game = scenario(player);
    let permanent = put(&mut game, foe, "Candy Trail", Zone::Battlefield);
    let land = put(&mut game, foe, "Swamp", Zone::Battlefield);
    game.change_controller(game.object_ref(permanent), player);
    let spell = put(&mut game, player, "Run Out of Town", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    pick_target(&mut game, Target::Card(permanent));
    pay(&mut game);
    resolve(&mut game);
    assert_eq!(game.actor(), Some(foe));
    for destination in [LibraryDestination::Top, LibraryDestination::Bottom] {
        let mut branch = game.clone();
        let object = branch.object_ref(permanent);
        act(
            &mut branch,
            Action::ChooseLibraryDestination {
                object,
                destination,
            },
        );
        let library = &branch.state.players[foe.index()].library;
        assert_eq!(
            match destination {
                LibraryDestination::Top => library.last(),
                _ => library.first(),
            },
            Some(&permanent),
        );
    }
}

#[test]
fn security_bypass_grants_solo_evasion_and_the_bearers_combat_damage_connive() {
    let player = Player::P0;
    let foe = player.other();
    let mut game = scenario(player);
    let bearer = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let blocker = put(&mut game, foe, "Hill Giant", Zone::Battlefield);
    let aura = put(&mut game, player, "Security Bypass", Zone::Hand);
    let discard = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(bearer)));
    settle(&mut game);
    let mut accompanied = game.clone();
    declare(&mut accompanied, &[bearer, ally]);
    resolve(&mut accompanied);
    let block = Action::Block {
        attacker: bearer,
        blocker,
    };
    assert!(accompanied.legal_actions().contains(&block));

    declare(&mut game, &[bearer]);
    resolve(&mut game);
    reject(&mut game, block);
    act(&mut game, Action::FinishBlockers);
    for _ in 0..8 {
        if matches!(game.state.pending, Pending::EffectDiscard { .. }) {
            break;
        }
        act(&mut game, Action::Pass);
    }
    assert_eq!(game.actor(), Some(player));
    act(&mut game, Action::Discard { card: discard });
    assert_eq!(game.counter_count(bearer, CounterKind::PlusOne), 1);
    assert_eq!(game.state.players[foe.index()].life, 18);
}

#[test]
fn sewer_crocodiles_discount_counts_distinct_mana_values_and_only_reduces_generic() {
    let player = Player::P0;
    let mut game = scenario(player);
    let crocodile = put(&mut game, player, "Sewer Crocodile", Zone::Battlefield);
    for name in [
        "Forest",
        "Llanowar Elves",
        "Bear Cub",
        "Grizzly Bears",
        "Inspiring Overseer",
    ] {
        put(&mut game, player, name, Zone::Graveyard);
    }
    game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 0];
    reject(&mut game, activation(crocodile, 0));
    put(&mut game, player, "Hill Giant", Zone::Graveyard);
    act(&mut game, activation(crocodile, 0));
    assert_eq!(game.mana_payment_domain().unwrap().generic, 0);
    pay(&mut game);
    settle(&mut game);
    assert!(game.keywords(crocodile).contains(Keywords::CANT_BE_BLOCKED));
    game.finish_cleanup();
    assert!(!game.keywords(crocodile).contains(Keywords::CANT_BE_BLOCKED));
}

#[test]
fn sleep_with_the_fishes_taps_prevents_step_untap_and_creates_a_fish_on_entry() {
    let player = Player::P0;
    let foe = player.other();
    let mut game = scenario(player);
    let victim = put(&mut game, foe, "Grizzly Bears", Zone::Battlefield);
    let aura = put(&mut game, player, "Sleep with the Fishes", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(victim)));
    resolve(&mut game);
    let mut departed = game.clone();
    departed.move_object(aura, Zone::Graveyard);
    settle(&mut departed);
    assert_eq!(tokens(&departed, player, FISH).len(), 1);
    settle(&mut game);
    assert_eq!(tokens(&game, player, FISH).len(), 1);
    assert!(game.object_view(victim).tapped);
    game.state.step = Step::End;
    resolve(&mut game);
    assert!(game.object_view(victim).tapped);
}

#[test]
fn slip_out_the_back_puts_the_counter_on_the_same_incarnation_before_phasing() {
    let player = Player::P0;
    let foe = player.other();
    let mut game = scenario(player);
    let creature = put(&mut game, foe, "Bear Cub", Zone::Battlefield);
    let equipment = put(&mut game, foe, "Short Bow", Zone::Battlefield);
    let object = game.object_ref(creature);
    assert!(game.attach_equipment(game.object_ref(equipment), object));
    let slip = put(&mut game, player, "Slip Out the Back", Zone::Hand);
    cast(&mut game, slip, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::PhasedOut);
    assert_eq!(game.object_view(equipment).zone, Zone::PhasedOut);
    assert_eq!(game.counter_count(creature, CounterKind::PlusOne), 1);
    game.phase_in_for_untap(foe);
    assert_eq!(game.object_ref(creature), object);
    assert!(game.on_battlefield(creature));
    assert_eq!(game.object_view(equipment).attached_to, Some(object));
}

#[test]
fn operative_copies_either_controller_but_earns_a_shield_only_for_its_own() {
    let player = Player::P0;
    let mut game = scenario(player);
    let own = put(&mut game, player, "Serra Angel", Zone::Battlefield);
    let foe = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let source = put(&mut game, player, "Undercover Operative", Zone::Hand);
    cast(&mut game, source, None);
    resolve(&mut game);
    let mut no_copy = game.clone();
    act(&mut no_copy, Action::ChooseEntryCopy { object: None });
    assert_eq!(no_copy.object_view(source).zone, Zone::Graveyard);
    for (target, shields) in [(foe, 0), (own, 1)] {
        let mut copied = game.clone();
        let object = Some(copied.object_ref(target));
        act(&mut copied, Action::ChooseEntryCopy { object });
        assert_eq!(
            copied.object_view(source).card,
            copied.object_view(target).card
        );
        assert_eq!(copied.counter_count(source, CounterKind::Shield), shields);
        assert_eq!(stats(&copied, source), stats(&copied, target));
    }
}

#[test]
fn wingshield_attacks_to_give_another_creature_flying_including_an_opponents() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Wingshield Agent", Zone::Hand);
    let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    cast(&mut game, source, None);
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::Shield), 1);
    game.state.objects[source as usize].summoning_sick = false;
    declare(&mut game, &[source]);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(source),
        },
    );
    pick_target(&mut game, Target::Card(enemy));
    settle(&mut game);
    assert!(game.keywords(enemy).contains(Keywords::FLYING));
    game.finish_cleanup();
    assert!(!game.keywords(enemy).contains(Keywords::FLYING));
}

#[test]
fn wiretapping_uses_the_first_draw_in_its_own_draw_step_and_checks_nine_after_drawing() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Wiretapping", Zone::Hand);
    let hidden = put(&mut game, player, "Grizzly Bears", Zone::Library);
    cast(&mut game, source, None);
    resolve(&mut game);
    resolve(&mut game);
    choose_hideaway(&mut game, player, hidden);
    let initial: Vec<_> = (0..6)
        .map(|_| put(&mut game, player, "Forest", Zone::Hand))
        .collect();
    game.begin_step(Step::Upkeep);
    game.draw(player);
    assert!(game.state.pending_triggers.is_empty());
    resolve(&mut game);
    assert_eq!(game.state.step, Step::Draw);
    assert_eq!(game.state.stack.len(), 1);
    let mut below = game.clone();
    below.move_object(initial[0], Zone::Exile);
    settle(&mut below);
    assert_eq!(below.object_view(hidden).zone, Zone::Exile);
    assert_eq!(below.state.players[player.index()].cards_drawn_this_turn, 3);
    resolve(&mut game);
    cast_hidden(&mut game, hidden);
    settle(&mut game);
    assert_eq!(game.object_view(hidden).zone, Zone::Battlefield);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 3);
}
