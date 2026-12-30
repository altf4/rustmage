//! Kaladesh green and multicolor cards through their authored rules.

use crate::support::*;
use rustmage::Card;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const ENERGY: PlayerCounterKind = PlayerCounterKind::Energy;
const BEAST: Card = Card::from_catalogue_id(17850);
const CONSTRUCT: Card = Card::from_catalogue_id(17851);
const NISSA_EMBLEM: Card = Card::from_catalogue_id(17852);
const SERVO: Card = Card::from_catalogue_id(5487);
const THOPTER: Card = Card::from_catalogue_id(5266);

fn name(label: &str) -> Card {
    Card::from_name(label).unwrap_or_else(|| panic!("missing card {label}"))
}

fn hand(game: &mut Game, actor: Player, label: &str) -> CardId {
    spawn(game, actor, name(label), Zone::Hand)
}

fn cast_from_hand(game: &mut Game, actor: Player, label: &str) -> CardId {
    let card = hand(game, actor, label);
    cast(game, card, None);
    card
}

fn enter(game: &mut Game, actor: Player, label: &str) -> CardId {
    let card = cast_from_hand(game, actor, label);
    settle(game);
    assert!(game.on_battlefield(card), "{label}");
    card
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn activate(game: &mut Game, card: CardId, ability: u16) {
    act(game, activation(card, ability));
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn energy(game: &Game, player: Player) -> u64 {
    game.state.players[player.index()].player_counter(ENERGY)
}

fn life(game: &Game, player: Player) -> i128 {
    game.state.players[player.index()].life
}

fn tokens(game: &Game, actor: Player, card: Card) -> Vec<CardId> {
    game.controlled_token_ids(actor)
        .filter(|&object| game.object_view(object).card == card)
        .collect()
}

fn attackers(game: &mut Game, cards: &[CardId]) {
    game.begin_step(Step::BeginCombat);
    pass_pair(game);
    for &card in cards {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

fn reach_end_combat(game: &mut Game) {
    for _ in 0..16 {
        if game.state.step == Step::EndCombat && game.state.stack.is_empty() {
            return;
        }
        choose(game, |action| {
            matches!(action, Action::Pass | Action::FinishBlockers)
        });
    }
    panic!("combat did not finish");
}

#[test]
fn stomper_and_judge_use_fixed_life_and_distinct_creature_counts() {
    let mut game = scenario(P);
    let first = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let other = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let land = put(&mut game, P, "Forest", Zone::Battlefield);
    let spare = put(&mut game, P, "Ornithopter", Zone::Battlefield);
    for (card, kind, amount) in [
        (first, CounterKind::PlusOne, 2),
        (second, CounterKind::PlusOne, 1),
        (other, CounterKind::PlusOne, 1),
        (land, CounterKind::PlusOne, 1),
        (spare, CounterKind::Stun, 1),
    ] {
        game.add_counter(card, kind, amount);
    }
    let top = game.state.players[P.index()]
        .library
        .last()
        .copied()
        .unwrap();
    let next = game.state.players[P.index()].library[6];

    let stomper = enter(&mut game, P, "Arborback Stomper");
    assert_eq!(life(&game, P), 25);
    assert_eq!(stats(&game, stomper), (5, 4));
    assert!(game.keywords(stomper).contains(Keywords::TRAMPLE));
    let judge = enter(&mut game, P, "Armorcraft Judge");
    assert_eq!(stats(&game, judge), (3, 3));
    assert_eq!(game.state.players[P.index()].library.len(), 6);
    for card in [top, next] {
        assert_eq!(game.object_view(card).zone, Zone::Hand);
    }
}

#[test]
fn energy_entry_and_paid_activations_use_the_player_reserve() {
    for actor in [P, Q] {
        let mut game = scenario(actor);
        let sage = enter(&mut game, actor, "Sage of Shaila's Claim");
        assert_eq!(stats(&game, sage), (2, 1));
        let virtuoso = enter(&mut game, actor, "Whirler Virtuoso");
        assert_eq!(energy(&game, actor), 6);
        for remaining in [3, 0] {
            activate(&mut game, virtuoso, 0);
            settle(&mut game);
            assert_eq!(energy(&game, actor), remaining);
        }
        reject(&mut game, activation(virtuoso, 0));
        for id in tokens(&game, actor, THOPTER) {
            assert_eq!(stats(&game, id), (1, 1));
            assert!(game.keywords(id).contains(Keywords::FLYING));
            assert_ne!(game.object_view(id).kinds & ARTIFACT_KIND, 0);
        }
        assert_eq!(tokens(&game, actor, THOPTER).len(), 2);
        assert!(!game.object_view(virtuoso).tapped);
    }
}

#[test]
fn hydra_places_a_counter_and_grants_hexproof_independently() {
    for prohibited in [false, true] {
        let mut game = scenario(P);
        if prohibited {
            put(&mut game, Q, "Blightbeetle", Zone::Battlefield);
        }
        let hydra = enter(&mut game, P, "Bristling Hydra");
        assert_eq!(energy(&game, P), 3);
        activate(&mut game, hydra, 0);
        settle(&mut game);
        assert_eq!(energy(&game, P), 0);
        assert_eq!(
            game.counter_count(hydra, CounterKind::PlusOne),
            u64::from(!prohibited)
        );
        assert!(game.keywords(hydra).contains(Keywords::HEXPROOF));
        reject(&mut game, activation(hydra, 0));
    }
}

#[test]
fn architect_counts_controlled_landfall_and_spends_eight_on_the_artifact_beast() {
    let mut game = scenario(P);
    let architect = enter(&mut game, P, "Architect of the Untamed");
    game.state.players[P.index()].add_player_counter(ENERGY, 7);
    reject(&mut game, activation(architect, 0));
    let land = hand(&mut game, P, "Forest");
    act(&mut game, Action::PlayLand { card: land });
    settle(&mut game);
    assert_eq!(energy(&game, P), 8);
    activate(&mut game, architect, 0);
    settle(&mut game);
    assert_eq!(energy(&game, P), 0);
    let beasts = tokens(&game, P, BEAST);
    assert_eq!(beasts.len(), 1);
    assert_eq!(stats(&game, beasts[0]), (6, 6));
    assert_ne!(game.object_view(beasts[0]).kinds & ARTIFACT_KIND, 0);
    assert!(!game.object_view(architect).tapped);
}

#[test]
fn creeping_mold_accepts_one_artifact_enchantment_or_land_and_either_seat() {
    for (target, owner) in [
        ("Darksteel Citadel", P),
        ("Glorious Anthem", Q),
        ("Forest", Q),
    ] {
        let mut game = scenario(P);
        let enemy_creature = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
        let object = put(&mut game, owner, target, Zone::Battlefield);
        let spell = hand(&mut game, P, "Creeping Mold");
        act(&mut game, Action::AnnounceCast { card: spell });
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(enemy_creature),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(object),
            },
        );
        pay(&mut game);
        settle(&mut game);
        let expected = if target == "Darksteel Citadel" {
            Zone::Battlefield
        } else {
            Zone::Graveyard
        };
        assert_eq!(game.object_view(object).zone, expected);
        assert!(game.on_battlefield(enemy_creature));
    }
}

#[test]
fn nature_s_way_grants_two_keywords_and_deals_one_way_creature_damage() {
    let mut game = scenario(P);
    let fighter = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let target = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let spell = hand(&mut game, P, "Nature's Way");
    announce(
        &mut game,
        spell,
        &[Target::Card(fighter), Target::Card(target)],
    );
    settle(&mut game);
    assert!(
        game.keywords(fighter)
            .contains(Keywords::TRAMPLE.union(Keywords::VIGILANCE))
    );
    assert_eq!(game.state.objects[target as usize].damage, 2);
    assert_eq!(game.state.objects[fighter as usize].damage, 0);
}

#[test]
fn gearsmith_returns_its_owners_artifact_land_or_creature() {
    for target in ["Darksteel Citadel", "Grizzly Bears"] {
        let mut game = scenario(P);
        let object = put(&mut game, P, target, Zone::Graveyard);
        let foe = put(&mut game, Q, target, Zone::Graveyard);
        let wrong = put(&mut game, P, "Glorious Anthem", Zone::Graveyard);
        let gearsmith = cast_from_hand(&mut game, P, "Restoration Gearsmith");
        pass_pair(&mut game);
        for other in [foe, wrong] {
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(other),
                },
            );
        }
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(object),
            },
        );
        settle(&mut game);
        assert!(game.on_battlefield(gearsmith));
        assert_eq!(game.object_view(object).zone, Zone::Hand);
    }
}

#[test]
fn hazardous_conditions_exempts_each_positive_counter_kind() {
    let mut game = scenario(P);
    let first = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let second = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let protected = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    game.add_counter(protected, CounterKind::Stun, 1);
    cast_from_hand(&mut game, P, "Hazardous Conditions");
    settle(&mut game);
    assert_eq!(stats(&game, first), (1, 1));
    assert_eq!(stats(&game, second), (1, 1));
    assert_eq!(stats(&game, protected), (3, 3));
    let late = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    assert_eq!(stats(&game, late), (3, 3));
}

#[test]
fn commencement_prevents_combat_to_players_and_leaves_combat_to_creatures() {
    let mut game = scenario(P);
    let blocked = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let unblocked = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let blocker = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    cast_from_hand(&mut game, P, "Commencement of Festivities");
    settle(&mut game);
    let burn = hand(&mut game, P, "Shock");
    cast(&mut game, burn, Some(Target::Player(Q)));
    settle(&mut game);
    attackers(&mut game, &[blocked, unblocked]);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::Block {
            blocker,
            attacker: blocked,
        },
    );
    act(&mut game, Action::FinishBlockers);
    reach_end_combat(&mut game);
    assert_eq!(life(&game, Q), 18);
    assert_eq!(game.object_view(blocked).zone, Zone::Graveyard);
    assert_eq!(game.object_view(blocker).zone, Zone::Graveyard);
}

fn next_main(game: &mut Game, actor: Player) {
    let turn = game.state.turn;
    for _ in 0..60 {
        if game.state.turn > turn && game.state.active == actor && game.state.step == Step::Main1 {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    panic!("next main phase was not reached");
}

fn scry(game: &mut Game, card: CardId, destination: LibraryDestination) {
    act(game, Action::ArrangeLibrary { card, destination });
}

#[test]
fn printed_fabricate_cards_resolve_both_branches_and_prohibited_placement() {
    for (label, amount, keyword) in [
        ("Highspire Artisan", 1, Keywords::REACH),
        ("Peema Outrider", 1, Keywords::TRAMPLE),
        (
            "Elegant Edgecrafters",
            2,
            Keywords::NO_POWER_LE_TWO_BLOCKERS,
        ),
        ("Cultivator of Blades", 2, Keywords::NONE),
    ] {
        for (blocked, accept) in [(false, false), (false, true), (true, true)] {
            let mut game = scenario(P);
            if blocked {
                put(&mut game, Q, "Blightbeetle", Zone::Battlefield);
            }
            let source = cast_from_hand(&mut game, P, label);
            pass_pair(&mut game);
            pass_pair(&mut game);
            if blocked {
                reject(&mut game, Action::ChooseOptional { accept: true });
            } else {
                act(&mut game, Action::ChooseOptional { accept });
            }
            assert_eq!(
                game.counter_count(source, CounterKind::PlusOne),
                if accept && !blocked { amount } else { 0 },
                "{label}"
            );
            assert_eq!(
                tokens(&game, P, SERVO).len() as u64,
                if accept && !blocked { 0 } else { amount },
                "{label}"
            );
            assert!(game.keywords(source).contains(keyword));
        }
    }
}

#[test]
fn cultivator_samples_its_power_and_boosts_only_other_attackers() {
    let mut game = scenario(P);
    let cultivator = spawn(
        &mut game,
        P,
        name("Cultivator of Blades"),
        Zone::Battlefield,
    );
    let other = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let idle = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    attackers(&mut game, &[cultivator, other]);
    game.add_counter(cultivator, CounterKind::PlusOne, 2);
    pass_pair(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(stats(&game, cultivator), (3, 3));
    assert_eq!(stats(&game, other), (5, 5));
    assert_eq!(stats(&game, idle), (2, 2));
}

#[test]
fn cultivator_may_shrink_other_attackers_using_live_or_last_known_negative_power() {
    let mut game = scenario(P);
    let cultivator = spawn(
        &mut game,
        P,
        name("Cultivator of Blades"),
        Zone::Battlefield,
    );
    let other = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let idle = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    game.add_counter(other, CounterKind::PlusOne, 2);
    let islands = [
        put(&mut game, P, "Island", Zone::Battlefield),
        put(&mut game, P, "Island", Zone::Battlefield),
        put(&mut game, P, "Island", Zone::Battlefield),
    ];
    let opposing_island = put(&mut game, Q, "Island", Zone::Battlefield);
    let shrink = hand(&mut game, P, "Befuddle");
    let bounce = hand(&mut game, Q, "Unsummon");
    attackers(&mut game, &[cultivator, other]);
    for card in islands {
        act(&mut game, Action::TapMana { card });
    }
    cast(&mut game, shrink, Some(Target::Card(cultivator)));
    pass_pair(&mut game);
    assert_eq!(stats(&game, cultivator), (-3, 1));

    let mut departed = game.clone();
    if departed.actor() == Some(P) {
        act(&mut departed, Action::Pass);
    }
    act(
        &mut departed,
        Action::TapMana {
            card: opposing_island,
        },
    );
    cast(&mut departed, bounce, Some(Target::Card(cultivator)));
    pass_pair(&mut departed);
    assert_eq!(departed.object_view(cultivator).zone, Zone::Hand);

    let mut decline = game.clone();
    pass_pair(&mut decline);
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(stats(&decline, other), (4, 4));

    for (state, description) in [(&mut game, "live"), (&mut departed, "last known")] {
        pass_pair(state);
        act(state, Action::ChooseOptional { accept: true });
        assert_eq!(stats(state, other), (1, 1), "{description} source power");
        assert_eq!(stats(state, idle), (2, 2));
        next_main(state, P);
        assert_eq!(stats(state, other), (4, 4), "it expires at cleanup");
    }
}

#[test]
fn attacking_energy_creatures_spend_the_printed_amount_for_their_own_bonus() {
    for (label, cost, before, after, has_trample) in [
        ("Thriving Rhino", 2, (2, 3), (3, 4), false),
        ("Riparian Tiger", 2, (4, 4), (6, 6), true),
        ("Voltaic Brawler", 1, (3, 2), (4, 3), true),
    ] {
        let mut game = scenario(P);
        let source = enter(&mut game, P, label);
        assert_eq!(energy(&game, P), 2);
        next_main(&mut game, P);
        attackers(&mut game, &[source]);
        pass_pair(&mut game);
        let mut decline = game.clone();
        act(&mut decline, Action::ChooseOptional { accept: false });
        assert_eq!(energy(&decline, P), 2, "{label}");
        assert_eq!(stats(&decline, source), before, "{label}");
        act(&mut game, Action::ChooseOptional { accept: true });
        assert_eq!(energy(&game, P), 2 - cost, "{label}");
        assert_eq!(stats(&game, source), after, "{label}");
        assert_eq!(
            game.keywords(source).contains(Keywords::TRAMPLE),
            has_trample,
            "{label}"
        );
    }
}

#[test]
fn cub_and_voyager_trigger_only_on_damage_to_the_player() {
    for (label, dealt_energy) in [("Longtusk Cub", 2), ("Empyreal Voyager", 3)] {
        let mut game = scenario(P);
        let source = spawn(&mut game, P, name(label), Zone::Battlefield);
        let walker = put(&mut game, Q, "Narset, Parter of Veils", Zone::Battlefield);
        game.add_counter(walker, CounterKind::Loyalty, 4);
        game.add_counter(source, CounterKind::PlusOne, 1);
        if label == "Empyreal Voyager" {
            assert!(
                game.keywords(source)
                    .contains(Keywords::FLYING.union(Keywords::TRAMPLE))
            );
        }

        let mut at_walker = game.clone();
        at_walker.begin_step(Step::BeginCombat);
        pass_pair(&mut at_walker);
        let defender = at_walker.object_ref(walker);
        act(
            &mut at_walker,
            Action::AttackPlaneswalker {
                card: source,
                defender,
            },
        );
        act(&mut at_walker, Action::FinishAttackers);
        reach_end_combat(&mut at_walker);
        assert_eq!(at_walker.counter_count(walker, CounterKind::Loyalty), 1);
        assert_eq!(energy(&at_walker, P), 0);

        attackers(&mut game, &[source]);
        reach_end_combat(&mut game);
        assert_eq!(life(&game, Q), 17);
        assert_eq!(energy(&game, P), dealt_energy);
        if label == "Longtusk Cub" {
            activate(&mut game, source, 0);
            settle(&mut game);
            assert_eq!(game.counter_count(source, CounterKind::PlusOne), 2);
            assert_eq!(energy(&game, P), 0);
        }
    }
}

#[test]
fn servant_is_sick_on_entry_then_can_spend_energy_for_mana_without_the_stack() {
    let mut game = scenario(P);
    let source = enter(&mut game, P, "Servant of the Conduit");
    let mana = Action::ActivateMana {
        card: source,
        ability: 0,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production: [0, 1, 0, 0, 0, 0],
    };
    assert_eq!(energy(&game, P), 2);
    reject(&mut game, mana.clone());
    next_main(&mut game, P);
    act(&mut game, mana.clone());
    assert_eq!(game.state.players[P.index()].mana, [0, 1, 0, 0, 0, 0]);
    assert!(game.state.stack.is_empty());
    assert_eq!(energy(&game, P), 1);
    reject(&mut game, mana);
}

#[test]
fn attune_reveals_only_a_basic_land_and_awards_energy_even_on_decline() {
    let mut game = scenario(P);
    let wrong = put(&mut game, P, "Evolving Wilds", Zone::Library);
    let right = put(&mut game, P, "Island", Zone::Library);
    cast_from_hand(&mut game, P, "Attune with Aether");
    pass_pair(&mut game);
    reject(&mut game, Action::ChooseSearch { card: wrong });
    let previous_rng = game.state.rng;
    let mut declined = game.clone();
    act(&mut declined, Action::FinishSearch);
    assert_eq!(energy(&declined, P), 2);
    assert_ne!(declined.state.rng, previous_rng);
    assert_eq!(declined.object_view(right).zone, Zone::Library);
    act(&mut game, Action::ChooseSearch { card: right });
    act(&mut game, Action::FinishSearch);
    assert_eq!(game.object_view(right).zone, Zone::Hand);
    assert_eq!(energy(&game, P), 2);
    assert!(game.observe(Q).known_hand.contains(&game.object_ref(right)));
}

#[test]
fn kingpin_observes_own_artifacts_and_lifelinks_in_combat() {
    let mut game = scenario(P);
    let kingpin = enter(&mut game, P, "Contraband Kingpin");
    let looked = put(&mut game, P, "Mountain", Zone::Library);
    cast_from_hand(&mut game, P, "Ornithopter");
    pass_pair(&mut game);
    pass_pair(&mut game);
    scry(&mut game, looked, LibraryDestination::Bottom);
    assert_eq!(game.state.players[P.index()].library[0], looked);
    let mut opposing = game.clone();
    opposing.state.active = Q;
    opposing.state.priority = Q;
    cast_from_hand(&mut opposing, Q, "Ornithopter");
    settle(&mut opposing);
    assert_eq!(opposing.state.players[P.index()].library[0], looked);

    next_main(&mut game, P);
    attackers(&mut game, &[kingpin]);
    reach_end_combat(&mut game);
    assert_eq!(life(&game, P), 21);
    assert_eq!(life(&game, Q), 19);
}

#[test]
fn kambal_drains_the_opponent_only_for_noncreature_casts() {
    let mut game = scenario(P);
    enter(&mut game, P, "Kambal, Consul of Allocation");
    let own = hand(&mut game, P, "Shock");
    cast(&mut game, own, Some(Target::Player(Q)));
    settle(&mut game);
    assert_eq!(life(&game, P), 20);
    assert_eq!(life(&game, Q), 18);

    game.state.active = Q;
    game.state.priority = Q;
    enter(&mut game, Q, "Ornithopter");
    assert_eq!(life(&game, P), 20);
    assert_eq!(life(&game, Q), 18);
    let spell = hand(&mut game, Q, "Shock");
    cast(&mut game, spell, Some(Target::Player(P)));
    pass_pair(&mut game);
    assert_eq!(life(&game, P), 22);
    assert_eq!(life(&game, Q), 16);
    settle(&mut game);
    assert_eq!(life(&game, P), 20);
}

#[test]
fn engineered_might_has_independent_targeted_and_group_modes() {
    let mut game = scenario(P);
    let own = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let spell = hand(&mut game, P, "Engineered Might");
    act(&mut game, Action::AnnounceCast { card: spell });
    let mut single = game.clone();
    act(&mut single, Action::ChooseMode { mode: 0 });
    act(
        &mut single,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    pay(&mut single);
    settle(&mut single);
    assert_eq!(stats(&single, other), (7, 7));
    assert!(single.keywords(other).contains(Keywords::TRAMPLE));
    assert_eq!(stats(&single, own), (2, 2));
    act(&mut game, Action::ChooseMode { mode: 1 });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, other), (2, 2));
    assert_eq!(stats(&game, own), (4, 4));
    assert!(game.keywords(own).contains(Keywords::VIGILANCE));
}

#[test]
fn oviya_pays_both_tap_costs_and_the_construct_keeps_its_sampled_size() {
    let mut game = scenario(P);
    let oviya = spawn(
        &mut game,
        P,
        name("Oviya Pashiri, Sage Lifecrafter"),
        Zone::Battlefield,
    );
    let other = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let mut servo_branch = game.clone();
    activate(&mut servo_branch, oviya, 0);
    settle(&mut servo_branch);
    assert!(servo_branch.object_view(oviya).tapped);
    assert_eq!(tokens(&servo_branch, P, SERVO).len(), 1);
    reject(&mut servo_branch, activation(oviya, 1));
    activate(&mut game, oviya, 1);
    settle(&mut game);
    assert!(game.object_view(oviya).tapped);
    let construct = tokens(&game, P, CONSTRUCT);
    assert_eq!(construct.len(), 1);
    assert_ne!(game.object_view(construct[0]).kinds & ARTIFACT_KIND, 0);
    assert_eq!(stats(&game, construct[0]), (2, 2));
    game.move_object(other, Zone::Graveyard);
    assert_eq!(stats(&game, construct[0]), (2, 2));
}

#[test]
fn motorist_scries_two_and_modifies_the_vehicle_it_actually_crews() {
    let mut game = scenario(P);
    let second = put(&mut game, P, "Mountain", Zone::Library);
    let first = put(&mut game, P, "Island", Zone::Library);
    let driver = cast_from_hand(&mut game, P, "Veteran Motorist");
    pass_pair(&mut game);
    pass_pair(&mut game);
    scry(&mut game, first, LibraryDestination::Bottom);
    scry(&mut game, second, LibraryDestination::Top);
    assert_eq!(game.state.players[P.index()].library[0], first);
    assert_eq!(game.top_library_card(P), Some(second));
    let vehicle = put(&mut game, P, "Irontread Crusher", Zone::Battlefield);
    let pilot = game.object_ref(driver);
    activate(&mut game, vehicle, 0);
    act(&mut game, Action::ChooseCrewer { object: pilot });
    act(&mut game, Action::FinishCrew);
    settle(&mut game);
    assert_eq!(stats(&game, vehicle), (7, 7));
    assert!(game.object_view(driver).tapped);
}

#[test]
fn rashmi_reveals_one_exact_card_and_uses_a_strict_mana_value_bound() {
    for player in [P, Q] {
        let mut game = scenario(player);
        spawn(
            &mut game,
            player,
            name("Rashmi, Eternities Crafter"),
            Zone::Battlefield,
        );
        let hidden = put(&mut game, player, "Mountain", Zone::Library);
        let top = put(&mut game, player, "Discovery // Dispersal", Zone::Library);
        let mut equal = game.clone();
        cast_from_hand(&mut equal, player, "Grizzly Bears");
        settle(&mut equal);
        assert_eq!(equal.object_view(top).zone, Zone::Hand);
        assert!(
            equal
                .observe(player.other())
                .known_hand
                .contains(&equal.object_ref(top))
        );
        cast_from_hand(&mut equal, player, "Grizzly Bears");
        settle(&mut equal);
        assert_eq!(equal.object_view(hidden).zone, Zone::Library);

        cast_from_hand(&mut game, player, "Hill Giant");
        pass_pair(&mut game);
        for viewer in [player, player.other()] {
            let look = game.observe(viewer).library_cast_look.unwrap();
            assert!(look.public);
            assert_eq!(look.cards.len(), 1);
            assert_eq!(look.cards[0].reference, game.object_ref(top));
        }
        assert!(game.legal_actions().iter().any(|a| matches!(
            a,
            Action::CastRevealedDuringResolution {
                face: CastFace::SplitLeft,
                ..
            }
        )));
        assert!(!game.legal_actions().iter().any(|a| matches!(
            a,
            Action::CastRevealedDuringResolution {
                face: CastFace::SplitRight,
                ..
            }
        )));
        act(&mut game, Action::FinishResolutionCasts);
        settle(&mut game);
        assert_eq!(game.object_view(top).zone, Zone::Hand);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
    }
}

#[test]
fn dubious_challenge_keeps_the_look_private_and_lets_its_target_deploy_first() {
    let mut game = scenario(P);
    let first = put(&mut game, P, "Containment Priest", Zone::Library);
    let second = put(&mut game, P, "Hill Giant", Zone::Library);
    let miss = put(&mut game, P, "Island", Zone::Library);
    let challenge = hand(&mut game, P, "Dubious Challenge");
    cast(&mut game, challenge, Some(Target::Player(Q)));
    pass_pair(&mut game);
    assert_eq!(
        game.observe(P).library_selection.unwrap().remaining.len(),
        10
    );
    assert!(game.observe(Q).library_selection.is_none());
    reject(&mut game, Action::SelectLibrary { card: miss });
    act(&mut game, Action::SelectLibrary { card: first });
    act(&mut game, Action::SelectLibrary { card: second });
    act(&mut game, Action::FinishLibrarySelection);
    assert_eq!(game.actor(), Some(Q));
    assert_eq!(game.object_view(first).zone, Zone::Exile);
    let object = game.object_ref(first);
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineEffectPayment);
    assert_eq!(decline.object_view(first).controller, P);
    assert!(decline.on_battlefield(second));
    act(&mut game, Action::ChooseEffectObject { object });
    assert_eq!(game.object_view(first).controller, Q);
    assert!(game.on_battlefield(first));
    assert_eq!(game.object_view(second).zone, Zone::Exile);
}

fn target(game: &mut Game, card: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(card),
        },
    );
}

#[test]
fn depala_stacks_her_two_lords_and_reveals_all_paid_x_cards() {
    let mut game = scenario(P);
    let depala = enter(&mut game, P, "Depala, Pilot Exemplar");
    let dwarf = spawn(&mut game, P, name("Veteran Motorist"), Zone::Battlefield);
    let foe = spawn(&mut game, Q, name("Veteran Motorist"), Zone::Battlefield);
    let vehicle = put(&mut game, P, "Irontread Crusher", Zone::Battlefield);
    let library_dwarf = spawn(&mut game, P, name("Veteran Motorist"), Zone::Library);
    let library_vehicle = put(&mut game, P, "Irontread Crusher", Zone::Library);
    let miss = put(&mut game, P, "Mountain", Zone::Library);
    assert_eq!(stats(&game, depala), (3, 3));
    assert_eq!(stats(&game, dwarf), (4, 2));
    assert_eq!(stats(&game, foe), (3, 1));
    game.state.players[P.index()].mana = [0, 0, 0, 0, 0, 3];

    let conductor = game.object_ref(depala);
    activate(&mut game, vehicle, 0);
    act(&mut game, Action::ChooseCrewer { object: conductor });
    act(&mut game, Action::FinishCrew);
    pass_pair(&mut game);
    act(&mut game, Action::ChooseX { value: 3 });
    act(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 3],
        },
    );
    assert_eq!(
        game.observe(Q).library_selection.unwrap().remaining.len(),
        3
    );
    reject(&mut game, Action::SelectLibrary { card: miss });
    reject(&mut game, Action::FinishLibrarySelection);
    for card in [library_dwarf, library_vehicle] {
        act(&mut game, Action::SelectLibrary { card });
    }
    act(&mut game, Action::FinishLibrarySelection);
    settle(&mut game);
    assert_eq!(stats(&game, vehicle), (7, 7));
    for card in [library_dwarf, library_vehicle] {
        assert_eq!(game.object_view(card).zone, Zone::Hand);
        assert!(game.observe(Q).known_hand.contains(&game.object_ref(card)));
    }
    assert_eq!(game.state.players[P.index()].library[0], miss);
    assert_eq!(game.state.players[P.index()].mana[5], 0);
}

#[test]
fn handicraft_charges_for_each_entrant_and_sacrifices_for_the_group_bonus() {
    let mut game = scenario(P);
    let craft = enter(&mut game, P, "Durable Handicraft");
    let rival = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let entrant = cast_from_hand(&mut game, P, "Grizzly Bears");
    pass_pair(&mut game);
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    assert_eq!(decline.counter_count(entrant, CounterKind::PlusOne), 0);
    act(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 1],
        },
    );
    assert_eq!(game.counter_count(entrant, CounterKind::PlusOne), 1);
    let other = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    activate(&mut game, craft, 0);
    assert_eq!(game.object_view(craft).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.counter_count(entrant, CounterKind::PlusOne), 2);
    assert_eq!(game.counter_count(other, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(rival, CounterKind::PlusOne), 0);
}

#[test]
fn guardian_tracks_controlled_nissa_planeswalkers_without_stacking() {
    let mut game = scenario(P);
    let guardian = enter(&mut game, P, "Guardian of the Great Conduit");
    let opponent = spawn(&mut game, Q, name("Nissa, Vital Force"), Zone::Battlefield);
    game.add_counter(opponent, CounterKind::Loyalty, 5);
    assert_eq!(stats(&game, guardian), (2, 4));
    assert!(game.keywords(guardian).contains(Keywords::REACH));
    assert!(!game.keywords(guardian).contains(Keywords::VIGILANCE));
    let first = enter(&mut game, P, "Nissa, Vital Force");
    let last = enter(&mut game, P, "Nissa, Nature's Artisan");
    assert_eq!(stats(&game, guardian), (4, 4));
    assert!(game.keywords(guardian).contains(Keywords::VIGILANCE));
    game.move_object(first, Zone::Graveyard);
    assert_eq!(stats(&game, guardian), (4, 4));
    game.move_object(last, Zone::Graveyard);
    assert_eq!(stats(&game, guardian), (2, 4));
    assert!(!game.keywords(guardian).contains(Keywords::VIGILANCE));
}

#[test]
fn nissa_natures_artisan_resolves_all_three_loyalty_abilities() {
    let mut game = scenario(P);
    let walker = enter(&mut game, P, "Nissa, Nature's Artisan");
    let own = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let land = put(&mut game, P, "Evolving Wilds", Zone::Library);
    let other = put(&mut game, P, "Hill Giant", Zone::Library);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 5);
    let mut grow = game.clone();
    activate(&mut grow, walker, 0);
    settle(&mut grow);
    assert_eq!(life(&grow, P), 23);
    assert_eq!(grow.counter_count(walker, CounterKind::Loyalty), 8);
    activate(&mut game, walker, 1);
    pass_pair(&mut game);
    assert_eq!(
        game.observe(Q).library_selection.unwrap().remaining.len(),
        2
    );
    reject(&mut game, Action::FinishLibrarySelection);
    reject(&mut game, Action::SelectLibrary { card: other });
    act(&mut game, Action::SelectLibrary { card: land });
    act(&mut game, Action::FinishLibrarySelection);
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    assert!(!game.object_view(land).tapped);
    assert_eq!(game.object_view(other).zone, Zone::Hand);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 1);

    grow.add_counter(walker, CounterKind::Loyalty, 4);
    next_main(&mut grow, P);
    activate(&mut grow, walker, 2);
    settle(&mut grow);
    assert_eq!(stats(&grow, own), (7, 7));
    assert!(grow.keywords(own).contains(Keywords::TRAMPLE));
    assert_eq!(stats(&grow, enemy), (2, 2));
    let late = put(&mut grow, P, "Grizzly Bears", Zone::Battlefield);
    assert_eq!(stats(&grow, late), (2, 2));
}

#[test]
fn nissa_vital_force_animates_and_recurs_and_its_emblem_observes_landfall() {
    let mut game = scenario(P);
    let walker = enter(&mut game, P, "Nissa, Vital Force");
    let land = put(&mut game, P, "Forest", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Forest", Zone::Battlefield);
    let recover = put(&mut game, P, "Invasion of Zendikar", Zone::Graveyard);
    let wrong = put(&mut game, P, "Shock", Zone::Graveyard);
    game.tap_objects_as(P, &[land]);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 5);
    let mut animate = game.clone();
    activate(&mut animate, walker, 0);
    reject(
        &mut animate,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    target(&mut animate, land);
    pay(&mut animate);
    settle(&mut animate);
    let view = animate.object_view(land);
    assert_eq!(
        view.kinds & (LAND_KIND | CREATURE_KIND),
        LAND_KIND | CREATURE_KIND
    );
    assert_eq!(stats(&animate, land), (5, 5));
    assert!(!view.tapped);
    assert!(view.keywords.contains(Keywords::HASTE));
    next_main(&mut animate, P);
    assert_eq!(animate.object_view(land).kinds & CREATURE_KIND, 0);

    let mut recur = game.clone();
    activate(&mut recur, walker, 1);
    reject(
        &mut recur,
        Action::ChooseTarget {
            target: Target::Card(wrong),
        },
    );
    target(&mut recur, recover);
    pay(&mut recur);
    settle(&mut recur);
    assert_eq!(recur.object_view(recover).zone, Zone::Hand);

    game.add_counter(walker, CounterKind::Loyalty, 1);
    activate(&mut game, walker, 2);
    settle(&mut game);
    assert!(!game.on_battlefield(walker));
    assert!(
        game.observe(P)
            .objects
            .iter()
            .any(|object| object.card == NISSA_EMBLEM && object.zone == Zone::Command)
    );
    let incoming = hand(&mut game, P, "Island");
    act(&mut game, Action::PlayLand { card: incoming });
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(decline.state.players[P.index()].cards_drawn_this_turn, 0);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
}

#[test]
fn saheeli_scries_copies_an_artifact_and_searches_for_different_names() {
    let mut game = scenario(P);
    let walker = enter(&mut game, P, "Saheeli Rai");
    let top = put(&mut game, P, "Mountain", Zone::Library);
    let original = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 3);

    let mut plus = game.clone();
    activate(&mut plus, walker, 0);
    pass_pair(&mut plus);
    scry(&mut plus, top, LibraryDestination::Bottom);
    settle(&mut plus);
    assert_eq!(plus.state.players[P.index()].library[0], top);
    assert_eq!(life(&plus, Q), 19);

    let mut minus = game.clone();
    activate(&mut minus, walker, 1);
    target(&mut minus, original);
    pay(&mut minus);
    settle(&mut minus);
    let copies = tokens(&minus, P, name("Grizzly Bears"));
    assert_eq!(copies.len(), 1);
    let copy = copies[0];
    assert_eq!(
        minus.object_view(copy).kinds & (ARTIFACT_KIND | CREATURE_KIND),
        ARTIFACT_KIND | CREATURE_KIND
    );
    assert!(minus.keywords(copy).contains(Keywords::HASTE));
    next_main(&mut minus, P);
    assert!(!minus.on_battlefield(copy));
    assert!(minus.on_battlefield(original));

    game.add_counter(walker, CounterKind::Loyalty, 4);
    let stone = put(&mut game, P, "Mind Stone", Zone::Library);
    let duplicate = put(&mut game, P, "Mind Stone", Zone::Library);
    let land = put(&mut game, P, "Darksteel Citadel", Zone::Library);
    let thopter = put(&mut game, P, "Ornithopter", Zone::Library);
    activate(&mut game, walker, 2);
    pass_pair(&mut game);
    act(&mut game, Action::ChooseSearch { card: stone });
    reject(&mut game, Action::ChooseSearch { card: duplicate });
    reject(&mut game, Action::ChooseSearch { card: top });
    act(&mut game, Action::ChooseSearch { card: land });
    act(&mut game, Action::ChooseSearch { card: thopter });
    act(&mut game, Action::FinishSearch);
    for card in [stone, land, thopter] {
        assert!(game.on_battlefield(card));
    }
}

#[test]
fn verdant_crescendo_gets_its_basic_then_the_exact_nissa_with_one_shuffle() {
    let mut game = scenario(P);
    let nissa = spawn(
        &mut game,
        P,
        name("Nissa, Nature's Artisan"),
        Zone::Graveyard,
    );
    let impostor = spawn(&mut game, P, name("Nissa, Vital Force"), Zone::Graveyard);
    let basic = put(&mut game, P, "Island", Zone::Library);
    cast_from_hand(&mut game, P, "Verdant Crescendo");
    pass_pair(&mut game);
    let unchanged = game.state.rng;
    act(&mut game, Action::ChooseSearch { card: basic });
    act(&mut game, Action::FinishSearch);
    assert!(game.object_view(basic).tapped);
    assert!(game.on_battlefield(basic));
    assert_eq!(game.state.rng, unchanged);
    reject(&mut game, Action::ChooseSearch { card: impostor });
    reject(&mut game, Action::FinishSearch);
    let mut expected_rng = unchanged;
    let mut expected = game.state.players[P.index()].library.to_vec();
    expected_rng.shuffle(&mut expected);
    act(&mut game, Action::ChooseSearch { card: nissa });
    act(&mut game, Action::FinishSearch);
    assert_eq!(game.state.rng, expected_rng);
    assert_eq!(
        game.state.players[P.index()].library.as_slice(),
        expected.as_slice()
    );
    assert_eq!(game.object_view(nissa).zone, Zone::Hand);
    assert!(game.observe(Q).known_hand.contains(&game.object_ref(nissa)));
}

#[test]
fn verdurous_gearhulk_locks_positive_shares_before_a_target_leaves() {
    let mut game = scenario(P);
    let target_creature = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let hulk = cast_from_hand(&mut game, P, "Verdurous Gearhulk");
    pass_pair(&mut game);
    assert!(game.keywords(hulk).contains(Keywords::TRAMPLE));
    let mut zero = game.clone();
    act(&mut zero, Action::FinishTargets);
    settle(&mut zero);
    assert_eq!(zero.counter_count(hulk, CounterKind::PlusOne), 0);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    target(&mut game, target_creature);
    target(&mut game, hulk);
    act(&mut game, Action::FinishTargets);
    reject(&mut game, Action::AllocateTargetAmount { amount: 0 });
    act(&mut game, Action::AllocateTargetAmount { amount: 1 });
    act(&mut game, Action::AllocateTargetAmount { amount: 3 });
    let mut stale = game.clone();
    stale.move_object(target_creature, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.counter_count(hulk, CounterKind::PlusOne), 3);
    settle(&mut game);
    assert_eq!(game.counter_count(hulk, CounterKind::PlusOne), 3);
    assert_eq!(game.counter_count(target_creature, CounterKind::PlusOne), 1);
}

#[test]
fn wildest_dreams_pays_twice_x_then_exiles_on_actual_resolution() {
    let mut game = scenario(P);
    let first = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    let last = put(&mut game, P, "Bear Cub", Zone::Graveyard);
    let wrong = put(&mut game, Q, "Grizzly Bears", Zone::Graveyard);
    let spell = hand(&mut game, P, "Wildest Dreams");
    act(&mut game, Action::AnnounceCast { card: spell });
    let mut zero = game.clone();
    act(&mut zero, Action::ChooseX { value: 0 });
    pay(&mut zero);
    settle(&mut zero);
    assert_eq!(zero.object_view(spell).zone, Zone::Exile);
    act(&mut game, Action::ChooseX { value: 2 });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(wrong),
        },
    );
    target(&mut game, first);
    target(&mut game, last);
    assert_eq!(game.mana_payment_domain().unwrap().generic, 4);
    pay(&mut game);
    let mut stale = game.clone();
    for card in [first, last] {
        stale.move_object(card, Zone::Exile);
    }
    settle(&mut stale);
    assert_eq!(stale.object_view(spell).zone, Zone::Graveyard);
    settle(&mut game);
    for card in [first, last] {
        assert_eq!(game.object_view(card).zone, Zone::Hand);
    }
    assert_eq!(game.object_view(spell).zone, Zone::Exile);
}
