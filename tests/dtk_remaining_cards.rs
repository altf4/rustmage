use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn select_target(game: &mut Game, card: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(card),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn produce(card: CardId, ability: u16, production: Mana) -> Action {
    Action::ActivateMana {
        card,
        ability,
        production,
        payment: [0; 6],
        counter_payment: Counters::default(),
    }
}

#[test]
fn each_monument_produces_its_two_colors_and_temporarily_becomes_its_dragon() {
    for (name, first, second) in [
        ("Atarka Monument", 3, 4),
        ("Dromoka Monument", 4, 0),
        ("Kolaghan Monument", 2, 3),
        ("Ojutai Monument", 0, 1),
        ("Silumgar Monument", 1, 2),
    ] {
        let mut game = scenario(P);
        let source = put(&mut game, P, name, Zone::Battlefield);
        let reference = game.object_ref(source);
        for (ability, color) in [(0, first), (1, second)] {
            let mut branch = game.clone();
            branch.state.players[P.index()].mana = [0; 6];
            let mut expected = [0; 6];
            expected[color] = 1;
            act(&mut branch, produce(source, ability, expected));
            assert_eq!(branch.state.players[P.index()].mana, expected, "{name}");
            assert!(branch.object_view(source).tapped);
        }
        let mut payment = [0; 6];
        payment[5] = 5;
        payment[second] = 1;
        game.state.players[P.index()].mana = payment;
        game.state.objects[source as usize].tapped = true;
        reject(&mut game, activation(source, 2));
        game.state.objects[source as usize].tapped = false;
        payment[first] = 1;
        payment[5] = 4;
        game.state.players[P.index()].mana = payment;
        act(&mut game, activation(source, 2));
        act(&mut game, Action::PayCosts { payment });
        settle(&mut game);
        let dragon = game.object_view(source);
        assert_eq!(dragon.reference, reference);
        assert_eq!(dragon.kinds, ARTIFACT_KIND | CREATURE_KIND, "{name}");
        assert_eq!(dragon.colors, (1 << first) | (1 << second));
        assert_eq!((dragon.power, dragon.toughness), (4, 4));
        assert!(dragon.has_subtype("Dragon"));
        assert!(dragon.keywords.contains(Keywords::FLYING));

        let changeling = put(&mut game, P, "Amoeboid Changeling", Zone::Battlefield);
        act(&mut game, activation(changeling, 0));
        select_target(&mut game, source);
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
        settle(&mut game);
        assert!(game.object_view(source).has_subtype("Goblin"), "{name}");

        game.state.players[P.index()].mana = payment;
        act(&mut game, activation(source, 2));
        act(&mut game, Action::PayCosts { payment });
        settle(&mut game);
        let dragon = game.object_view(source);
        assert_eq!(dragon.kinds, ARTIFACT_KIND | CREATURE_KIND);
        assert!(dragon.has_subtype("Dragon"), "{name}");
        assert!(!dragon.has_subtype("Goblin"), "{name}");

        let mut enchanted = game.clone();
        let timestamp = enchanted.next_role_timestamp();
        enchanted
            .state
            .roles
            .get_or_insert_default()
            .animations
            .push(characteristic_layers::enchantment_noncreature_form(
                reference, timestamp,
            ));
        assert_eq!(enchanted.object_view(source).kinds, ENCHANTMENT_KIND);
        enchanted.state.players[P.index()].mana = payment;
        act(&mut enchanted, activation(source, 2));
        act(&mut enchanted, Action::PayCosts { payment });
        settle(&mut enchanted);
        assert_eq!(
            enchanted.object_view(source).kinds,
            ARTIFACT_KIND | CREATURE_KIND | ENCHANTMENT_KIND,
            "{name}"
        );
        game.finish_cleanup();
        assert_eq!(game.object_view(source).kinds, ARTIFACT_KIND);
        assert!(!game.object_view(source).keywords.contains(Keywords::FLYING));
    }
}

#[test]
fn dragonloft_idol_uses_the_live_presence_of_a_controlled_dragon_once() {
    let mut game = scenario(P);
    let idol = put(&mut game, P, "Dragonloft Idol", Zone::Battlefield);
    let hostile = put(&mut game, Q, "Shivan Dragon", Zone::Battlefield);
    let bonus = Keywords::FLYING.union(Keywords::TRAMPLE);
    assert_eq!(stats(&game, idol), (3, 3));
    assert!(!game.keywords(idol).intersects(bonus));
    let own = put(&mut game, P, "Shivan Dragon", Zone::Battlefield);
    game.change_controller(game.object_ref(hostile), P);
    assert_eq!(stats(&game, idol), (4, 4));
    assert!(game.keywords(idol).contains(bonus));
    game.move_object(own, Zone::Graveyard);
    assert_eq!(stats(&game, idol), (4, 4));
    game.change_controller(game.object_ref(hostile), Q);
    assert_eq!(stats(&game, idol), (3, 3));
    assert!(!game.keywords(idol).intersects(bonus));
}

#[test]
fn gate_smasher_equips_for_three_and_only_stays_on_a_large_creature() {
    let mut game = scenario(P);
    let gear = put(&mut game, P, "Gate Smasher", Zone::Battlefield);
    let small = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let large = put(&mut game, P, "Giant Spider", Zone::Battlefield);
    game.state.players[P.index()].mana = [0, 0, 0, 0, 0, 2];
    reject(&mut game, activation(gear, 0));
    game.state.players[P.index()].mana[5] = 3;
    let mut unsuitable = game.clone();
    act(&mut unsuitable, activation(gear, 0));
    select_target(&mut unsuitable, small);
    pay(&mut unsuitable);
    settle(&mut unsuitable);
    assert_eq!(unsuitable.object_view(gear).attached_to, None);

    act(&mut game, activation(gear, 0));
    select_target(&mut game, large);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(
        game.object_view(gear).attached_to,
        Some(game.object_ref(large))
    );
    assert_eq!(stats(&game, large), (5, 4));
    assert!(game.keywords(large).contains(Keywords::TRAMPLE));
    game.add_counter(large, CounterKind::MinusOne, 1);
    game.state_based_actions();
    assert_eq!(stats(&game, large), (1, 3));
    assert!(!game.keywords(large).contains(Keywords::TRAMPLE));
    assert_eq!(game.object_view(gear).attached_to, None);
}

#[test]
fn haven_keeps_its_dragon_mana_restricted_and_recovers_either_owned_type() {
    let mut game = scenario(P);
    let land = put(
        &mut game,
        P,
        "Haven of the Spirit Dragon",
        Zone::Battlefield,
    );
    let dragon_spell = put(&mut game, P, "Dragon Egg", Zone::Hand);
    let non_dragon = put(&mut game, P, "Vampire Nighthawk", Zone::Hand);
    let dragon_card = put(&mut game, P, "Shivan Dragon", Zone::Graveyard);
    let ugin = put(&mut game, P, "Ugin, the Spirit Dragon", Zone::Graveyard);
    let wrong = put(&mut game, P, "Bear Cub", Zone::Graveyard);
    let hostile = put(&mut game, Q, "Dragon Egg", Zone::Graveyard);
    game.state.players[P.index()].mana = [0; 6];
    let mut colorless = game.clone();
    act(&mut colorless, produce(land, 0, [0, 0, 0, 0, 0, 1]));
    assert_eq!(colorless.state.players[P.index()].mana, [0, 0, 0, 0, 0, 1]);
    assert!(colorless.observe(P).mana_lots.is_empty());
    for color in 0..5 {
        let mut branch = game.clone();
        let mut production = [0; 6];
        production[color] = 1;
        act(&mut branch, produce(land, 1, production));
        assert_eq!(branch.observe(P).mana_lots.len(), 1);
        assert_eq!(branch.observe(P).mana_lots[0].amounts, production);
    }

    let mut black = game.clone();
    black.state.players[P.index()].mana = [0, 0, 1, 0, 0, 2];
    act(&mut black, produce(land, 1, [0, 0, 1, 0, 0, 0]));
    reject(&mut black, Action::AnnounceCast { card: non_dragon });

    let mut mana = game.clone();
    mana.state.players[P.index()].mana = [0, 0, 0, 0, 0, 2];
    act(&mut mana, produce(land, 1, [0, 0, 0, 1, 0, 0]));
    cast(&mut mana, dragon_spell, None);
    settle(&mut mana);
    assert!(mana.on_battlefield(dragon_spell));

    for recipient in [dragon_card, ugin] {
        let mut branch = game.clone();
        branch.state.players[P.index()].mana = [0, 0, 0, 0, 0, 2];
        act(&mut branch, activation(land, 2));
        for ineligible in [wrong, hostile] {
            reject(
                &mut branch,
                Action::ChooseTarget {
                    target: Target::Card(ineligible),
                },
            );
        }
        select_target(&mut branch, recipient);
        pay(&mut branch);
        settle(&mut branch);
        assert_eq!(branch.object_view(recipient).zone, Zone::Hand);
        assert_eq!(branch.object_view(land).zone, Zone::Graveyard);
    }
}

#[test]
fn stormrider_rig_can_attach_to_the_exact_entrant_or_equip_normally() {
    let mut game = scenario(P);
    let rig = put(&mut game, P, "Stormrider Rig", Zone::Battlefield);
    let incumbent = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let entrant = put(&mut game, P, "Grizzly Bears", Zone::Hand);
    act(&mut game, activation(rig, 0));
    select_target(&mut game, incumbent);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, incumbent), (3, 3));
    cast(&mut game, entrant, None);
    passes(&mut game);
    passes(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(
        decline.object_view(rig).attached_to,
        Some(decline.object_ref(incumbent))
    );
    act(&mut game, Action::ChooseOptional { accept: true });
    settle(&mut game);
    assert_eq!(
        game.object_view(rig).attached_to,
        Some(game.object_ref(entrant))
    );
    assert_eq!(stats(&game, entrant), (3, 3));
    assert_eq!(stats(&game, incumbent), (2, 2));
}

#[test]
fn tapestry_needs_an_actual_noncreature_cast_and_pays_to_tap_for_one_card() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Tapestry of the Ages", Zone::Battlefield);
    let bear = put(&mut game, P, "Bear Cub", Zone::Hand);
    let growth = put(&mut game, P, "Giant Growth", Zone::Hand);
    reject(&mut game, activation(source, 0));
    cast(&mut game, bear, None);
    settle(&mut game);
    reject(&mut game, activation(source, 0));
    cast(&mut game, growth, Some(Target::Card(bear)));
    settle(&mut game);
    let before = game.hand_count(P);
    game.state.players[P.index()].mana = [0, 0, 0, 0, 0, 2];
    act(&mut game, activation(source, 0));
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(source).tapped);
    assert_eq!(game.state.players[P.index()].mana, [0; 6]);
    assert_eq!(game.hand_count(P), before + 1);
}

fn turn_up(game: &mut Game, name: &str, cost: Mana) -> ObjectRef {
    let card = put(game, P, name, Zone::Hand);
    act(game, Action::AnnounceMorph { card });
    let public = game
        .state
        .announcing
        .as_ref()
        .unwrap()
        .item
        .source
        .unwrap()
        .id;
    act(
        game,
        Action::PayCosts {
            payment: [0, 0, 0, 0, 0, 3],
        },
    );
    settle(game);
    let object = game.object_ref(public);
    assert_eq!(stats(game, public), (2, 2), "{name}");
    assert!(game.is_face_down(object));
    assert_eq!(game.keywords(public), Keywords::NONE);
    game.state.players[P.index()].mana = [8; 6];
    act(
        game,
        Action::BeginMorphFaceUp {
            object,
            cost: ManaCost {
                colored: [cost[0], cost[1], cost[2], cost[3], cost[4], 0],
                generic: cost[5],
            },
        },
    );
    act(game, Action::PayFaceUp { payment: cost });
    assert_eq!(game.object_ref(public), object);
    assert_eq!(
        game.counter_count(public, CounterKind::PlusOne),
        1,
        "{name}"
    );
    object
}

#[test]
fn printed_megamorph_creatures_use_their_own_costs_keywords_and_dragon_group() {
    for (name, cost, size, keywords, boosts_dragons) in [
        (
            "Aven Sunstriker",
            [1, 0, 0, 0, 0, 4],
            (2, 2),
            Keywords::FLYING.union(Keywords::DOUBLE_STRIKE),
            false,
        ),
        (
            "Dirgur Nemesis",
            [0, 1, 0, 0, 0, 6],
            (7, 6),
            Keywords::DEFENDER,
            false,
        ),
        (
            "Aerie Bowmasters",
            [0, 0, 0, 0, 1, 5],
            (4, 5),
            Keywords::REACH,
            false,
        ),
        (
            "Belltoll Dragon",
            [0, 2, 0, 0, 0, 5],
            (4, 4),
            Keywords::FLYING.union(Keywords::HEXPROOF),
            true,
        ),
        (
            "Acid-Spewer Dragon",
            [0, 0, 2, 0, 0, 5],
            (4, 4),
            Keywords::FLYING.union(Keywords::DEATHTOUCH),
            true,
        ),
    ] {
        let mut game = scenario(P);
        let yours = put(&mut game, P, "Dragon Egg", Zone::Battlefield);
        let theirs = put(&mut game, Q, "Dragon Egg", Zone::Battlefield);
        let bear = put(&mut game, P, "Bear Cub", Zone::Battlefield);
        let face = turn_up(&mut game, name, cost);
        settle(&mut game);
        assert_eq!(stats(&game, face.card), size, "{name}");
        assert!(game.keywords(face.card).contains(keywords), "{name}");
        assert_eq!(game.counter_count(face.card, CounterKind::PlusOne), 1);
        assert_eq!(
            game.counter_count(yours, CounterKind::PlusOne),
            u64::from(boosts_dragons)
        );
        assert_eq!(game.counter_count(theirs, CounterKind::PlusOne), 0);
        assert_eq!(game.counter_count(bear, CounterKind::PlusOne), 0);
    }
}

#[test]
fn atarka_efreet_damages_a_player_and_ainok_survivalist_only_targets_hostile_gear() {
    let mut game = scenario(P);
    let efreet = turn_up(&mut game, "Atarka Efreet", [0, 0, 0, 1, 0, 2]);
    assert_eq!(stats(&game, efreet.card), (6, 2));
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 19);

    game.state.players[P.index()].mana = [8; 6];
    let your_gear = put(&mut game, P, "Mind Stone", Zone::Battlefield);
    let their_gear = put(&mut game, Q, "Mind Stone", Zone::Battlefield);
    let scout = turn_up(&mut game, "Ainok Survivalist", [0, 0, 0, 0, 1, 1]);
    assert_eq!(stats(&game, scout.card), (3, 2));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(your_gear),
        },
    );
    select_target(&mut game, their_gear);
    settle(&mut game);
    assert!(game.on_battlefield(your_gear));
    assert_eq!(game.object_view(their_gear).zone, Zone::Graveyard);
}

#[test]
fn anafenza_and_aven_tactician_bolster_the_smallest_friendly_creature() {
    let mut game = scenario(P);
    let small = put(&mut game, P, "Llanowar Elves", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Llanowar Elves", Zone::Battlefield);
    let anafenza = put(&mut game, P, "Anafenza, Kin-Tree Spirit", Zone::Hand);
    cast(&mut game, anafenza, None);
    settle(&mut game);
    assert_eq!(game.counter_count(small, CounterKind::PlusOne), 0);
    let bear = put(&mut game, P, "Bear Cub", Zone::Hand);
    cast(&mut game, bear, None);
    settle(&mut game);
    assert_eq!(game.counter_count(small, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(enemy, CounterKind::PlusOne), 0);

    let mut tactician = scenario(P);
    let aven = put(&mut tactician, P, "Aven Tactician", Zone::Hand);
    cast(&mut tactician, aven, None);
    settle(&mut tactician);
    assert!(tactician.keywords(aven).contains(Keywords::FLYING));
    assert_eq!(stats(&tactician, aven), (3, 4));
}

#[test]
fn arashin_foremost_and_battle_mastery_grant_double_strike_to_their_own_recipients() {
    let mut game = scenario(P);
    let warrior = put(&mut game, P, "Goblin Piker", Zone::Battlefield);
    let bear = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Goblin Piker", Zone::Battlefield);
    let arashin = put(&mut game, P, "Arashin Foremost", Zone::Hand);
    cast(&mut game, arashin, None);
    passes(&mut game);
    for wrong in [bear, enemy, arashin] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(wrong),
            },
        );
    }
    select_target(&mut game, warrior);
    settle(&mut game);
    assert!(game.keywords(arashin).contains(Keywords::DOUBLE_STRIKE));
    assert!(game.keywords(warrior).contains(Keywords::DOUBLE_STRIKE));

    let aura = put(&mut game, P, "Battle Mastery", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(enemy)));
    settle(&mut game);
    assert!(game.keywords(enemy).contains(Keywords::DOUBLE_STRIKE));
    game.move_object(aura, Zone::Graveyard);
    assert!(!game.keywords(enemy).contains(Keywords::DOUBLE_STRIKE));
}

#[test]
fn blessed_reincarnation_exiles_the_opposing_creature_and_deploys_its_controllers_reveal() {
    let mut game = scenario(P);
    let target = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let friend = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let top_creature = put(&mut game, Q, "Hill Giant", Zone::Library);
    let top_noncreature = put(&mut game, Q, "Island", Zone::Library);
    let spell = put(&mut game, P, "Blessed Reincarnation", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(friend),
        },
    );
    select_target(&mut game, target);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(target).zone, Zone::Exile);
    assert_eq!(game.object_view(top_creature).zone, Zone::Battlefield);
    assert_eq!(game.object_view(top_creature).controller, Q);
    assert_eq!(game.object_view(top_noncreature).zone, Zone::Library);
    assert_eq!(game.object_view(spell).zone, Zone::Exile);
}

#[test]
fn clone_legion_copies_the_target_players_current_creatures_without_counters() {
    let mut game = scenario(P);
    put(&mut game, P, "Llanowar Elves", Zone::Battlefield);
    let bear = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    put(&mut game, Q, "Mind Stone", Zone::Battlefield);
    game.add_counter(bear, CounterKind::PlusOne, 2);
    let spell = put(&mut game, P, "Clone Legion", Zone::Hand);
    cast(&mut game, spell, Some(Target::Player(Q)));
    settle(&mut game);
    let tokens = game.controlled_token_ids(P).collect::<Vec<_>>();
    assert_eq!(tokens.len(), 2);
    let mut sizes: Vec<_> = tokens.iter().map(|&id| stats(&game, id)).collect();
    sizes.sort();
    assert_eq!(sizes, [(2, 2), (3, 3)]);
    assert_eq!(stats(&game, bear), (4, 4));
}

#[test]
fn dance_of_the_skywise_changes_subtypes_base_abilities_and_color_until_cleanup() {
    let mut game = scenario(P);
    let own = put(&mut game, P, "Vampire Nighthawk", Zone::Battlefield);
    let foe = put(&mut game, Q, "Vampire Nighthawk", Zone::Battlefield);
    game.add_counter(own, CounterKind::PlusOne, 1);
    let dance = put(&mut game, P, "Dance of the Skywise", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: dance });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(foe),
        },
    );
    select_target(&mut game, own);
    pay(&mut game);
    settle(&mut game);
    let changed = game.object_view(own);
    assert_eq!(
        (changed.power, changed.toughness, changed.colors),
        (5, 5, colors::BLUE)
    );
    assert!(changed.has_subtype("Dragon") && changed.has_subtype("Illusion"));
    assert!(!changed.has_subtype("Vampire"));
    assert_eq!(changed.keywords, Keywords::FLYING);
    game.finish_cleanup();
    assert_eq!(stats(&game, own), (3, 4));
    assert!(
        game.keywords(own)
            .contains(Keywords::DEATHTOUCH.union(Keywords::LIFELINK))
    );
}

#[test]
fn arashin_sovereign_gives_its_former_controller_an_optional_owner_library_choice() {
    let mut game = scenario(P);
    let card = put(&mut game, Q, "Arashin Sovereign", Zone::Battlefield);
    assert!(game.keywords(card).contains(Keywords::FLYING));
    game.change_controller(game.object_ref(card), P);
    let murder = put(&mut game, P, "Murder", Zone::Hand);
    cast(&mut game, murder, Some(Target::Card(card)));
    passes(&mut game);
    passes(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(decline.object_view(card).zone, Zone::Graveyard);
    act(&mut game, Action::ChooseOptional { accept: true });
    let object = game.object_ref(card);
    assert_eq!(game.actor(), Some(P));
    assert!(game.observe(Q).target_library.is_none());
    for destination in [LibraryDestination::Top, LibraryDestination::Bottom] {
        let mut branch = game.clone();
        act(
            &mut branch,
            Action::ChooseLibraryDestination {
                object,
                destination,
            },
        );
        assert_eq!(branch.object_view(card).zone, Zone::Library);
        assert!(branch.state.players[Q.index()].library.contains(&card));
    }
}

#[test]
fn the_actual_creature_triggers_keep_their_cast_entry_and_target_distinctions() {
    let mut game = scenario(P);
    let dancer = put(&mut game, P, "Cunning Breezedancer", Zone::Battlefield);
    let shaman = put(&mut game, P, "Ambuscade Shaman", Zone::Hand);
    cast(&mut game, shaman, None);
    settle(&mut game);
    assert_eq!(stats(&game, shaman), (4, 4));
    assert_eq!(stats(&game, dancer), (4, 4));
    let growth = put(&mut game, P, "Giant Growth", Zone::Hand);
    cast(&mut game, growth, Some(Target::Card(shaman)));
    settle(&mut game);
    assert_eq!(stats(&game, dancer), (6, 6));
    assert_eq!(stats(&game, shaman), (7, 7));

    let mut game = scenario(P);
    let dragon = put(&mut game, P, "Boltwing Marauder", Zone::Battlefield);
    let hostile = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let entrant = put(&mut game, P, "Grizzly Bears", Zone::Hand);
    cast(&mut game, entrant, None);
    passes(&mut game);
    select_target(&mut game, hostile);
    settle(&mut game);
    assert!(game.keywords(dragon).contains(Keywords::FLYING));
    assert_eq!(stats(&game, hostile), (4, 2));
    assert_eq!(stats(&game, entrant), (2, 2));
}

#[test]
fn blood_chin_fanatic_sacrifices_another_warrior_and_uses_its_paid_power() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Blood-Chin Fanatic", Zone::Battlefield);
    let warrior = put(&mut game, P, "Goblin Piker", Zone::Battlefield);
    let bear = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    game.add_counter(warrior, CounterKind::PlusOne, 2);
    act(&mut game, activation(source, 0));
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    for wrong in [source, bear] {
        let object = game.object_ref(wrong);
        reject(&mut game, Action::ChooseAdditionalCost { object });
    }
    let object = game.object_ref(warrior);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(warrior).zone, Zone::Graveyard);
    assert_eq!(game.state.players[P.index()].life, 24);
    assert_eq!(game.state.players[Q.index()].life, 16);
}

fn begin_combat(game: &mut Game) {
    game.begin_step(Step::BeginCombat);
    game.prepare_triggers();
    passes(game);
}

#[test]
fn attacking_rager_and_onslaught_grant_their_distinct_combat_keywords() {
    let mut game = scenario(P);
    put(&mut game, P, "Berserkers' Onslaught", Zone::Battlefield);
    let rager = put(&mut game, P, "Blood-Chin Rager", Zone::Battlefield);
    let ally = put(&mut game, P, "Goblin Piker", Zone::Battlefield);
    let bear = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut game, Q, "Goblin Piker", Zone::Battlefield);
    begin_combat(&mut game);
    for card in [rager, bear] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    passes(&mut game);
    assert!(
        game.keywords(rager)
            .contains(Keywords::MENACE.union(Keywords::DOUBLE_STRIKE))
    );
    assert!(game.keywords(ally).contains(Keywords::MENACE));
    assert!(!game.keywords(ally).contains(Keywords::DOUBLE_STRIKE));
    assert!(game.keywords(bear).contains(Keywords::DOUBLE_STRIKE));
    assert!(!game.keywords(bear).contains(Keywords::MENACE));
    assert!(
        !game
            .keywords(foe)
            .intersects(Keywords::MENACE.union(Keywords::DOUBLE_STRIKE))
    );
}

#[test]
fn butcher_glee_grows_grants_lifelink_and_supplies_one_regeneration_shield() {
    let mut game = scenario(P);
    let bear = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut game, P, "Butcher's Glee", Zone::Hand);
    let murder = put(&mut game, P, "Murder", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(bear)));
    settle(&mut game);
    assert_eq!(stats(&game, bear), (5, 2));
    assert!(game.keywords(bear).contains(Keywords::LIFELINK));
    let reference = game.object_ref(bear);
    cast(&mut game, murder, Some(Target::Card(bear)));
    settle(&mut game);
    assert_eq!(game.object_ref(bear), reference);
    assert!(game.object_view(bear).tapped);
    let second = put(&mut game, P, "Murder", Zone::Hand);
    cast(&mut game, second, Some(Target::Card(bear)));
    settle(&mut game);
    assert_eq!(game.object_view(bear).zone, Zone::Graveyard);
}

#[test]
fn commune_with_lava_exiles_its_exact_x_and_permits_play_at_ordinary_costs() {
    let mut game = scenario(P);
    let creature = put(&mut game, P, "Bear Cub", Zone::Library);
    let land = put(&mut game, P, "Island", Zone::Library);
    let spell = put(&mut game, P, "Commune with Lava", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseX { value: 2 });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Exile);
    assert_eq!(game.object_view(land).zone, Zone::Exile);
    act(&mut game, Action::PlayLand { card: land });
    assert!(game.on_battlefield(land));
    let mut poor = game.clone();
    poor.state.players[P.index()].mana = [0; 6];
    poor.state.objects[land as usize].tapped = true;
    let cast_from_exile = Action::AnnounceExile { card: creature };
    reject(&mut poor, cast_from_exile.clone());
    act(&mut game, cast_from_exile);
    pay(&mut game);
    settle(&mut game);
    assert!(game.on_battlefield(creature));
}

#[test]
fn assault_formation_opens_defender_attacks_and_assigns_boosted_toughness() {
    let mut game = scenario(P);
    let formation = put(&mut game, P, "Assault Formation", Zone::Battlefield);
    let wall = put(&mut game, P, "Wall of Runes", Zone::Battlefield);
    act(&mut game, activation(formation, 0));
    select_target(&mut game, wall);
    pay(&mut game);
    settle(&mut game);
    act(&mut game, activation(formation, 1));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, wall), (0, 5));
    begin_combat(&mut game);
    act(&mut game, Action::Attack { card: wall });
    act(&mut game, Action::FinishAttackers);
    for _ in 0..12 {
        if game.state.step == Step::EndCombat {
            break;
        }
        choose(&mut game, |a| {
            matches!(a, Action::Pass | Action::FinishBlockers)
        });
    }
    assert_eq!(game.state.players[Q.index()].life, 15);
}

#[test]
fn formidable_pummeler_and_circle_require_eight_friendly_power() {
    let mut game = scenario(P);
    let pummeler = put(&mut game, P, "Atarka Pummeler", Zone::Battlefield);
    let circle = put(&mut game, P, "Circle of Elders", Zone::Battlefield);
    let foe = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let tap = produce(circle, 0, [0, 0, 0, 0, 0, 3]);
    assert!(game.keywords(circle).contains(Keywords::VIGILANCE));
    reject(&mut game, activation(pummeler, 0));
    reject(&mut game, tap.clone());
    let bear = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    act(&mut game, tap);
    assert!(game.object_view(circle).tapped);
    act(&mut game, activation(pummeler, 0));
    pay(&mut game);
    settle(&mut game);
    for card in [pummeler, circle, bear] {
        assert!(game.keywords(card).contains(Keywords::MENACE));
    }
    assert!(!game.keywords(foe).contains(Keywords::MENACE));
}

#[test]
fn avatar_of_the_resolute_counts_other_friendly_creatures_and_keeps_its_keywords() {
    let mut game = scenario(P);
    let bear = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let giant = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    for (card, count) in [(bear, 3), (giant, 1), (enemy, 2)] {
        game.add_counter(card, CounterKind::PlusOne, count);
    }
    let avatar = put(&mut game, P, "Avatar of the Resolute", Zone::Hand);
    cast(&mut game, avatar, None);
    settle(&mut game);
    assert!(
        game.keywords(avatar)
            .contains(Keywords::REACH.union(Keywords::TRAMPLE))
    );
    assert_eq!(game.counter_count(avatar, CounterKind::PlusOne), 2);
    assert_eq!(stats(&game, avatar), (5, 4));
}

#[test]
fn atarkas_command_applies_its_untargeted_pairs_with_an_optional_hand_land() {
    let mut game = scenario(P);
    let bear = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let land = put(&mut game, P, "Forest", Zone::Hand);
    let command = put(&mut game, P, "Atarka's Command", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: command });
    act(&mut game, Action::ChooseMode { mode: 5 });
    pay(&mut game);
    passes(&mut game);
    assert!(game.observe(Q).hand_deployment.is_none());
    let object = game.object_ref(land);
    act(&mut game, Action::PutHandLand { object });
    settle(&mut game);
    assert!(game.on_battlefield(land));
    assert!(!game.object_view(land).tapped);
    assert_eq!(stats(&game, bear), (3, 3));
    assert!(game.keywords(bear).contains(Keywords::REACH));

    let command = put(&mut game, P, "Atarka's Command", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: command });
    act(&mut game, Action::ChooseMode { mode: 0 });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 17);
    assert!(game.state.players[Q.index()].cannot_gain_life_until_cleanup);
    assert!(!game.state.players[P.index()].cannot_gain_life_until_cleanup);
}

#[test]
fn collected_company_privately_deploys_two_eligible_creatures_and_bottoms_the_rest() {
    let mut game = scenario(P);
    let high = put(&mut game, P, "Shivan Dragon", Zone::Library);
    let noncreature = put(&mut game, P, "Island", Zone::Library);
    let first = put(&mut game, P, "Grizzly Bears", Zone::Library);
    let second = put(&mut game, P, "Bear Cub", Zone::Library);
    let third = put(&mut game, P, "Llanowar Elves", Zone::Library);
    let spell = put(&mut game, P, "Collected Company", Zone::Hand);
    cast(&mut game, spell, None);
    passes(&mut game);
    assert!(game.observe(Q).library_selection.is_none());
    for card in [high, noncreature] {
        reject(&mut game, Action::SelectLibrary { card });
    }
    for card in [first, second] {
        act(&mut game, Action::SelectLibrary { card });
    }
    assert!(
        !game
            .legal_actions()
            .contains(&Action::SelectLibrary { card: third })
    );
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    for _ in 0..6 {
        if matches!(game.state.pending, Pending::Priority) {
            break;
        }
        choose(&mut game, |a| {
            matches!(a, Action::OrderLibraryBottom { .. })
        });
    }
    assert!(game.on_battlefield(first) && game.on_battlefield(second));
    assert_eq!(game.object_view(high).zone, Zone::Library);
    assert_eq!(game.object_view(third).zone, Zone::Library);
}
