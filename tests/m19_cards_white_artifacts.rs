use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;

fn settle_white(game: &mut Game) {
    for _ in 0..48 {
        match game.state.pending {
            Pending::Priority if game.state.stack.is_empty() && game.state.resolving.is_none() => {
                return;
            }
            Pending::Priority => act(game, Action::Pass),
            Pending::OrderTriggers { .. } => choose(game, |action| *action != Action::Concede),
            _ => panic!("unexpected pending choice {:?}", game.state.pending),
        }
    }
    panic!("48-action resolution budget exhausted");
}

fn play(game: &mut Game, player: Player, name: &str, target: Option<Target>) -> CardId {
    let id = put(game, player, name, Zone::Hand);
    cast(game, id, target);
    settle_white(game);
    id
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn target(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}

fn activate(game: &mut Game, id: CardId, ability: u16, target: Option<Target>) {
    activate_paying_counters(game, id, ability, target, Counters::default());
}

fn activate_paying_counters(
    game: &mut Game,
    id: CardId,
    ability: u16,
    target: Option<Target>,
    counter_payment: Counters,
) {
    act(
        game,
        Action::AnnounceActivate {
            card: id,
            ability,
            counter_payment,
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

fn attackers(game: &mut Game) {
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    for _ in 0..20 {
        if game.state.pending == Pending::Attackers {
            return;
        }
        act(game, Action::Pass);
    }
    panic!("did not reach declaring attackers");
}

fn factory_count(game: &Game, player: Player, factory: u16) -> usize {
    game.controlled_token_ids(player)
        .filter(|&id| game.object_view(id).card == Card::from_catalogue_id(factory))
        .count()
}

#[test]
fn printed_white_and_artifact_bodies_enter_with_their_printed_characteristics() {
    for (name, power, toughness, keywords, kinds) in [
        ("Field Creeper", 2, 1, Keywords::NONE, 17),
        ("Knight of the Tusk", 3, 7, Keywords::VIGILANCE, 1),
        ("Loxodon Line Breaker", 3, 2, Keywords::NONE, 1),
        ("Oreskos Swiftclaw", 3, 1, Keywords::NONE, 1),
        ("Rustwing Falcon", 1, 2, Keywords::FLYING, 1),
        ("Silverbeak Griffin", 2, 2, Keywords::FLYING, 1),
        ("Sun Sentinel", 2, 2, Keywords::VIGILANCE, 1),
    ] {
        let mut game = scenario(P);
        let id = play(&mut game, P, name, None);
        assert_eq!(game.object_view(id).zone, Zone::Battlefield, "{name}");
        assert_eq!(stats(&game, id), (power, toughness), "{name}");
        assert_eq!(game.keywords(id), keywords, "{name}");
        assert_eq!(game.object_view(id).kinds, kinds, "{name}");
    }
}

#[test]
fn white_targeted_spells_apply_distinct_exact_temporary_or_exile_effects() {
    for (name, change, grant) in [
        ("Aegis of the Heavens", (1, 7), Keywords::NONE),
        ("Mighty Leap", (2, 2), Keywords::FLYING),
    ] {
        let mut game = scenario(P);
        let bear = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
        let unrelated = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
        play(&mut game, P, name, Some(Target::Card(bear)));
        assert_eq!(stats(&game, bear), (2 + change.0, 2 + change.1));
        assert_eq!(game.keywords(bear), grant);
        assert_eq!(stats(&game, unrelated), (2, 2));
        game.begin_step(Step::Cleanup);
        game.finish_cleanup();
        assert_eq!(stats(&game, bear), (2, 2));
        assert_eq!(game.keywords(bear), Keywords::NONE);
    }
    let mut game = scenario(P);
    let one = put(&mut game, P.other(), "Candy Trail", Zone::Battlefield);
    let two = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut game, P, "Isolate", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(&mut game, target(two));
    act(&mut game, target(one));
    pay(&mut game);
    settle_white(&mut game);
    assert_eq!(game.object_view(one).zone, Zone::Exile);
    assert_eq!(game.object_view(two).zone, Zone::Battlefield);
}

#[test]
fn white_creature_arrivals_count_and_strengthen_actual_recipients() {
    let mut combat = scenario(P);
    let own = put(&mut combat, P, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut combat, P.other(), "Grizzly Bears", Zone::Battlefield);
    let angel = play(&mut combat, P, "Angel of the Dawn", None);
    assert_eq!(stats(&combat, angel), (4, 4));
    assert_eq!(
        combat.keywords(angel),
        Keywords::FLYING.union(Keywords::VIGILANCE)
    );
    assert_eq!(stats(&combat, own), (3, 3));
    assert_eq!(combat.keywords(own), Keywords::VIGILANCE);
    assert_eq!(stats(&combat, enemy), (2, 2));
    let cavalry = play(&mut combat, P, "Gallant Cavalry", None);
    assert_eq!(stats(&combat, cavalry), (2, 2));
    assert_eq!(combat.keywords(cavalry), Keywords::VIGILANCE);
    assert_eq!(factory_count(&combat, P, 5259), 1);
    let target_card = put(&mut combat, P, "Cavalry Drillmaster", Zone::Hand);
    cast(&mut combat, target_card, None);
    pass_pair(&mut combat);
    act(&mut combat, target(enemy));
    settle_white(&mut combat);
    assert_eq!(stats(&combat, enemy), (4, 2));
    assert!(combat.keywords(enemy).contains(Keywords::FIRST_STRIKE));

    let mut life = scenario(P);
    play(&mut life, P, "Ajani's Welcome", None);
    assert_eq!(life.state.players[P.index()].life, 20);
    play(&mut life, P, "Grizzly Bears", None);
    assert_eq!(life.state.players[P.index()].life, 21);
    play(&mut life, P, "Dwarven Priest", None);
    assert_eq!(life.state.players[P.index()].life, 24);
    assert_eq!(life.state.players[P.other().index()].life, 20);
}

#[test]
fn aethershield_target_needs_both_types_and_keeps_the_exact_recipient() {
    let mut game = scenario(P);
    let eligible = put(&mut game, P, "Field Creeper", Zone::Battlefield);
    let creature = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let artifact = put(&mut game, P, "Candy Trail", Zone::Battlefield);
    let opposing = put(&mut game, P.other(), "Field Creeper", Zone::Battlefield);
    put(&mut game, P, "Aethershield Artificer", Zone::Battlefield);
    game.begin_step(Step::BeginCombat);
    game.prepare_triggers();
    for id in [creature, artifact, opposing] {
        reject(&mut game, target(id));
    }
    act(&mut game, target(eligible));
    settle_white(&mut game);
    assert_eq!(stats(&game, eligible), (4, 3));
    assert!(game.keywords(eligible).contains(Keywords::INDESTRUCTIBLE));
    assert_eq!(stats(&game, creature), (2, 2));
}

#[test]
fn artifact_costs_use_the_actual_source_and_counter_kind() {
    for (name, tapping, discard_source) in [
        ("Arcane Encyclopedia", true, false),
        ("Fountain of Renewal", false, true),
        ("Pendulum of Patterns", true, true),
    ] {
        let mut game = scenario(P);
        let id = play(&mut game, P, name, None);
        if name == "Fountain of Renewal" {
            game.begin_step(Step::Upkeep);
            game.prepare_triggers();
            settle_white(&mut game);
            assert_eq!(game.state.players[P.index()].life, 21);
        } else if name == "Pendulum of Patterns" {
            assert_eq!(game.state.players[P.index()].life, 23);
        }
        let top = game.top_library_card(P).unwrap();
        let mut already_tapped = game.clone();
        already_tapped.state.objects[id as usize].tapped = true;
        let announcement = Action::AnnounceActivate {
            card: id,
            ability: 0,
            counter_payment: Counters::default(),
        };
        if tapping {
            reject(&mut already_tapped, announcement);
        } else {
            act(&mut already_tapped, announcement);
            pay(&mut already_tapped);
            settle_white(&mut already_tapped);
            assert_eq!(already_tapped.object_view(top).zone, Zone::Hand);
        }
        activate(&mut game, id, 0, None);
        settle_white(&mut game);
        assert_eq!(game.object_view(top).zone, Zone::Hand);
        assert_eq!(
            game.object_view(id).zone,
            if discard_source {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
        if !discard_source {
            assert!(game.object_view(id).tapped);
        }
    }

    let mut game = scenario(P);
    let hoard = play(&mut game, P, "Dragon's Hoard", None);
    let ally = put(&mut game, P, "Shivan Dragon", Zone::Hand);
    cast(&mut game, ally, None);
    settle_white(&mut game);
    assert_eq!(game.counter_count(hoard, CounterKind::Gold), 1);
    game.add_counter(hoard, CounterKind::Charge, 1);
    let mut mana = game.clone();
    choose(
        &mut mana,
        |action| matches!(action, Action::ActivateMana { card, .. } if *card == hoard),
    );
    assert!(mana.object_view(hoard).tapped);
    assert_eq!(mana.counter_count(hoard, CounterKind::Gold), 1);
    activate_paying_counters(
        &mut game,
        hoard,
        0,
        None,
        Counters::of(CounterKind::Gold, 1),
    );
    settle_white(&mut game);
    assert_eq!(game.counter_count(hoard, CounterKind::Gold), 0);
    assert_eq!(game.counter_count(hoard, CounterKind::Charge), 1);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
}

#[test]
fn apparatus_and_millstone_apply_exact_targeted_costs_and_destinations() {
    let mut game = scenario(P);
    let apparatus = play(&mut game, P, "Explosive Apparatus", None);
    let target_creature = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    activate(&mut game, apparatus, 0, Some(Target::Card(target_creature)));
    assert_eq!(game.object_view(apparatus).zone, Zone::Graveyard);
    settle_white(&mut game);
    assert_eq!(game.object_view(target_creature).zone, Zone::Graveyard);
    let stone = play(&mut game, P, "Millstone", None);
    let old = game.state.players[P.other().index()].library.to_vec();
    let opponent = P.other();
    activate(&mut game, stone, 0, Some(Target::Player(opponent)));
    settle_white(&mut game);
    assert!(game.object_view(stone).tapped);
    for &id in &old[old.len() - 2..] {
        assert_eq!(game.object_view(id).zone, Zone::Graveyard);
    }
    assert_eq!(
        game.state.players[opponent.index()].library.len(),
        old.len() - 2
    );
}

#[test]
fn cathars_and_auras_follow_live_type_and_attachment_conditions() {
    let mut game = scenario(P);
    let cleric = play(&mut game, P, "Court Cleric", None);
    let guardian = play(&mut game, P, "Gearsmith Guardian", None);
    let strider = play(&mut game, P, "Tezzeret's Strider", None);
    assert_eq!(stats(&game, cleric), (1, 1));
    assert_eq!(stats(&game, guardian), (3, 5));
    assert!(!game.keywords(strider).contains(Keywords::MENACE));
    let blue = put(&mut game, P.other(), "Cloudkin Seer", Zone::Battlefield);
    assert_eq!(stats(&game, guardian), (3, 5));
    game.change_controller(game.object_ref(blue), P);
    assert_eq!(stats(&game, guardian), (5, 5));
    let ajani = put(
        &mut game,
        P,
        "Ajani, Adversary of Tyrants",
        Zone::Battlefield,
    );
    game.add_counter(ajani, CounterKind::Loyalty, 4);
    assert_eq!(stats(&game, cleric), (2, 2));
    let tezzeret = put(
        &mut game,
        P,
        "Tezzeret, Betrayer of Flesh",
        Zone::Battlefield,
    );
    game.add_counter(tezzeret, CounterKind::Loyalty, 5);
    assert!(game.keywords(strider).contains(Keywords::MENACE));
    game.move_object(tezzeret, Zone::Graveyard);
    assert!(!game.keywords(strider).contains(Keywords::MENACE));

    let pledge = play(
        &mut game,
        P,
        "Knight's Pledge",
        Some(Target::Card(guardian)),
    );
    assert_eq!(stats(&game, guardian), (7, 7));
    let valor = play(&mut game, P, "Knightly Valor", Some(Target::Card(guardian)));
    assert_eq!(stats(&game, guardian), (9, 9));
    assert!(game.keywords(guardian).contains(Keywords::VIGILANCE));
    assert_eq!(factory_count(&game, P, 5259), 1);
    game.move_object(pledge, Zone::Graveyard);
    game.move_object(valor, Zone::Graveyard);
    assert_eq!(stats(&game, guardian), (5, 5));
    assert!(!game.keywords(guardian).contains(Keywords::VIGILANCE));
}

#[test]
fn cage_and_cleric_move_only_the_bound_player_or_permanent() {
    let mut game = scenario(P);
    let creature = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    let cage = put(&mut game, P, "Hieromancer's Cage", Zone::Hand);
    cast(&mut game, cage, None);
    pass_pair(&mut game);
    act(&mut game, target(creature));
    let mut left_first = game.clone();
    left_first.move_object(cage, Zone::Graveyard);
    settle_white(&mut left_first);
    assert_eq!(left_first.object_view(creature).zone, Zone::Battlefield);
    settle_white(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Exile);
    game.move_object(cage, Zone::Graveyard);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);

    let cleric = play(&mut game, P, "Remorseful Cleric", None);
    let opposing_card = put(&mut game, P.other(), "Mountain", Zone::Graveyard);
    activate(&mut game, cleric, 0, Some(Target::Player(P.other())));
    settle_white(&mut game);
    assert_eq!(game.object_view(opposing_card).zone, Zone::Exile);
    assert_eq!(game.object_view(cage).zone, Zone::Graveyard);
    assert_eq!(game.object_view(cleric).zone, Zone::Graveyard);
}

#[test]
fn private_white_artifact_and_small_creature_looks_offer_only_matching_cards() {
    for (name, eligible, wrong, targeted, expected) in [
        ("Ajani's Influence", "Grizzly Bears", "Island", true, None),
        (
            "Militia Bugler",
            "Grizzly Bears",
            "Hill Giant",
            false,
            Some("Grizzly Bears"),
        ),
        (
            "Tezzeret's Gatebreaker",
            "Candy Trail",
            "Mountain",
            false,
            Some("Candy Trail"),
        ),
        (
            "Tezzeret's Gatebreaker",
            "Cloudkin Seer",
            "Hill Giant",
            false,
            Some("Cloudkin Seer"),
        ),
    ] {
        let mut game = scenario(P);
        let body = put(&mut game, P, "Bear Cub", Zone::Battlefield);
        let source = put(&mut game, P, name, Zone::Hand);
        let good = put(
            &mut game,
            P,
            if targeted {
                "Rustwing Falcon"
            } else {
                eligible
            },
            Zone::Library,
        );
        let bad = put(&mut game, P, wrong, Zone::Library);
        cast(&mut game, source, targeted.then_some(Target::Card(body)));
        pass_pair(&mut game);
        if !targeted {
            pass_pair(&mut game);
        }
        let choices = game.observe(P).library_selection.unwrap();
        assert!(!choices.public);
        assert!(game.observe(P.other()).library_selection.is_none());
        assert!(choices.candidates.contains(&game.object_ref(good)));
        reject(&mut game, Action::SelectLibrary { card: bad });
        act(&mut game, Action::SelectLibrary { card: good });
        if game
            .legal_actions()
            .contains(&Action::FinishLibrarySelection)
        {
            act(&mut game, Action::FinishLibrarySelection);
        }
        assert_eq!(game.object_view(good).zone, Zone::Hand);
        if let Some(name) = expected {
            assert_eq!(game.object_view(good).card.name(), name);
        } else {
            assert_eq!(game.counter_count(body, CounterKind::PlusOne), 2);
        }
        if name == "Tezzeret's Gatebreaker" {
            activate(&mut game, source, 0, None);
            settle_white(&mut game);
            assert_eq!(game.object_view(source).zone, Zone::Graveyard);
            let late = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
            let blocker = put(&mut game, P.other(), "Hill Giant", Zone::Battlefield);
            assert!(!game.can_block_pair(blocker, late));
        }
    }
}

#[test]
fn amulet_and_wand_link_exact_player_targeted_packets_and_opponent_cards() {
    let mut amulet = scenario(P.other());
    put(&mut amulet, P, "Amulet of Safekeeping", Zone::Battlefield);
    let creature = put(&mut amulet, P, "Grizzly Bears", Zone::Battlefield);
    let shock = put(&mut amulet, P.other(), "Shock", Zone::Hand);
    let mut other = amulet.clone();
    cast(&mut other, shock, Some(Target::Card(creature)));
    assert_eq!(other.state.stack.len(), 1);
    cast(&mut amulet, shock, Some(Target::Player(P)));
    let victim = amulet.state.stack[0].id;
    pass_pair(&mut amulet);
    assert_eq!(amulet.actor(), Some(P.other()));
    let mut paid = amulet.clone();
    choose(&mut paid, |action| {
        matches!(action, Action::PayResolutionMana { .. })
    });
    assert_eq!(paid.state.stack.last().unwrap().id, victim);
    settle_white(&mut paid);
    assert_eq!(paid.state.players[P.index()].life, 18);
    act(&mut amulet, Action::DeclineResolutionMana);
    assert!(amulet.state.stack.is_empty());

    let mut wand = scenario(P);
    let source = play(&mut wand, P, "Chaos Wand", None);
    let hit = put(&mut wand, P.other(), "Opt", Zone::Library);
    let prefix = put(&mut wand, P.other(), "Island", Zone::Library);
    activate(&mut wand, source, 0, Some(Target::Player(P.other())));
    pass_pair(&mut wand);
    let offered = wand.object_ref(hit);
    act(
        &mut wand,
        Action::CastExiledDuringResolution {
            object: offered,
            face: CastFace::Normal,
        },
    );
    if matches!(wand.state.pending, Pending::PayCosts { .. }) {
        pay(&mut wand);
    }
    if matches!(wand.state.pending, Pending::ResolutionCasts { .. }) {
        act(&mut wand, Action::FinishResolutionCasts);
    }
    assert_eq!(wand.object_view(prefix).zone, Zone::Library);
    assert_eq!(wand.object_view(hit).zone, Zone::Stack);
    let packet = wand.state.stack.last().unwrap();
    assert_eq!(packet.controller, P);
    assert_eq!(packet.cast.unwrap().payment, [0; 6]);
}

#[test]
fn nova_modes_and_transmogrifying_wand_apply_exact_destroy_and_tokens() {
    for mode in 0..=1 {
        let mut game = scenario(P);
        let body = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
        let artifact = put(&mut game, P.other(), "Arcane Signet", Zone::Battlefield);
        let enchantment = put(&mut game, P, "Impact Tremors", Zone::Battlefield);
        let overlap = put(&mut game, P.other(), "Field Creeper", Zone::Battlefield);
        let spell = put(&mut game, P, "Cleansing Nova", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, Action::ChooseMode { mode });
        pay(&mut game);
        settle_white(&mut game);
        assert_eq!(
            game.object_view(body).zone,
            if mode == 0 {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
        for id in [artifact, enchantment] {
            assert_eq!(
                game.object_view(id).zone,
                if mode == 1 {
                    Zone::Graveyard
                } else {
                    Zone::Battlefield
                }
            );
        }
        assert_eq!(game.object_view(overlap).zone, Zone::Graveyard);
    }

    let mut game = scenario(P);
    let source = play(&mut game, P, "Transmogrifying Wand", None);
    let creature = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    game.state.objects[creature as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
    assert_eq!(game.counter_count(source, CounterKind::Charge), 3);
    activate_paying_counters(
        &mut game,
        source,
        0,
        Some(Target::Card(creature)),
        Counters::of(CounterKind::Charge, 1),
    );
    settle_white(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
    assert_eq!(factory_count(&game, P.other(), 11893), 1);
    let ox = game.controlled_token_ids(P.other()).next().unwrap();
    assert_eq!(stats(&game, ox), (2, 4));
    assert_eq!(game.counter_count(source, CounterKind::Charge), 2);
    assert!(game.object_view(source).tapped);
}

#[test]
fn novice_knight_gargoyle_and_shield_mare_distinguish_evasion_and_live_defender() {
    let mut game = scenario(P);
    let novice = put(&mut game, P, "Novice Knight", Zone::Battlefield);
    let sentinel = put(&mut game, P, "Gargoyle Sentinel", Zone::Battlefield);
    let mare = play(&mut game, P, "Shield Mare", None);
    assert_eq!(game.state.players[P.index()].life, 23);
    assert!(game.keywords(novice).contains(Keywords::DEFENDER));
    let red = put(&mut game, P.other(), "Goblin Piker", Zone::Battlefield);
    let other = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    assert!(!game.can_block_pair(red, mare));
    assert!(game.can_block_pair(other, mare));
    let mut no_attachment = game.clone();
    attackers(&mut no_attachment);
    reject(&mut no_attachment, Action::Attack { card: novice });
    reject(&mut no_attachment, Action::Attack { card: sentinel });
    play(&mut game, P, "Knight's Pledge", Some(Target::Card(novice)));
    activate(&mut game, sentinel, 0, None);
    settle_white(&mut game);
    assert!(!game.keywords(sentinel).contains(Keywords::DEFENDER));
    assert!(game.keywords(sentinel).contains(Keywords::FLYING));
    attackers(&mut game);
    act(&mut game, Action::Attack { card: novice });
    act(&mut game, Action::Attack { card: sentinel });
}

#[test]
fn attacking_white_creatures_and_sword_bind_the_declared_attack_and_token_entry() {
    let mut game = scenario(P);
    let warleader = put(&mut game, P, "Leonin Warleader", Zone::Battlefield);
    let stag = put(&mut game, P, "Star-Crowned Stag", Zone::Battlefield);
    let courser = put(&mut game, P, "Pegasus Courser", Zone::Battlefield);
    let defender = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    let sword = play(&mut game, P, "Sigiled Sword of Valeron", None);
    activate(&mut game, sword, 0, Some(Target::Card(stag)));
    settle_white(&mut game);
    assert_eq!(stats(&game, stag), (5, 3));
    assert!(game.has_subtype(stag, "Knight"));
    assert!(game.keywords(stag).contains(Keywords::VIGILANCE));
    attackers(&mut game);
    for id in [warleader, stag, courser] {
        act(&mut game, Action::Attack { card: id });
    }
    act(&mut game, Action::FinishAttackers);
    for _ in 0..24 {
        match game.state.pending {
            Pending::Priority if game.state.stack.is_empty() => break,
            Pending::Priority => act(&mut game, Action::Pass),
            Pending::OrderTriggers { .. } => {
                choose(&mut game, |action| {
                    matches!(action, Action::PutTrigger { .. })
                });
            }
            Pending::Targets { .. } => {
                choose(&mut game, |action| {
                    matches!(action, Action::ChooseTarget {
                    target: Target::Card(id),
                } if *id == defender || *id == warleader)
                });
            }
            _ => panic!("unexpected combat trigger choice {:?}", game.state.pending),
        }
    }
    assert!(game.object_view(defender).tapped);
    assert!(game.keywords(warleader).contains(Keywords::FLYING));
    assert_eq!(factory_count(&game, P, 5252), 2);
    assert_eq!(factory_count(&game, P, 5259), 1);
    for id in game.controlled_token_ids(P) {
        let view = game.object_view(id);
        assert!(game.state.attackers.iter().any(|attack| attack.card == id));
        assert_eq!(view.tapped, view.card == Card::from_catalogue_id(5252));
    }
}

#[test]
fn planeswalkers_use_exact_targets_loyalty_and_controller_counts() {
    let mut adversary = scenario(P);
    let first = put(&mut adversary, P, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut adversary, P.other(), "Bear Cub", Zone::Battlefield);
    let cheap = put(&mut adversary, P, "Rustwing Falcon", Zone::Graveyard);
    let expensive = put(&mut adversary, P, "Hill Giant", Zone::Graveyard);
    let ajani = play(&mut adversary, P, "Ajani, Adversary of Tyrants", None);
    assert_eq!(adversary.counter_count(ajani, CounterKind::Loyalty), 4);
    let mut restore = adversary.clone();
    act(
        &mut restore,
        Action::AnnounceActivate {
            card: ajani,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    reject(&mut restore, target(expensive));
    act(&mut restore, target(cheap));
    if matches!(restore.state.pending, Pending::PayCosts { .. }) {
        pay(&mut restore);
    }
    settle_white(&mut restore);
    assert_eq!(restore.object_view(cheap).zone, Zone::Battlefield);
    assert_eq!(restore.counter_count(ajani, CounterKind::Loyalty), 2);

    let mut emblem = adversary.clone();
    emblem.add_counter(ajani, CounterKind::Loyalty, 4);
    activate(&mut emblem, ajani, 2, None);
    settle_white(&mut emblem);
    emblem.begin_step(Step::End);
    emblem.prepare_triggers();
    settle_white(&mut emblem);
    assert_eq!(factory_count(&emblem, P, 5252), 3);

    act(
        &mut adversary,
        Action::AnnounceActivate {
            card: ajani,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(&mut adversary, target(first));
    reject(&mut adversary, target(first));
    act(&mut adversary, target(second));
    if matches!(adversary.state.pending, Pending::PayCosts { .. }) {
        pay(&mut adversary);
    }
    settle_white(&mut adversary);
    assert_eq!(adversary.counter_count(first, CounterKind::PlusOne), 1);
    assert_eq!(adversary.counter_count(second, CounterKind::PlusOne), 1);

    let mut counselor = scenario(P);
    let body = put(&mut counselor, P, "Grizzly Bears", Zone::Battlefield);
    let opposing = put(&mut counselor, P.other(), "Bear Cub", Zone::Battlefield);
    let ajani = play(&mut counselor, P, "Ajani, Wise Counselor", None);
    assert_eq!(counselor.counter_count(ajani, CounterKind::Loyalty), 5);
    let mut growth = counselor.clone();
    activate(&mut growth, ajani, 1, None);
    settle_white(&mut growth);
    assert_eq!(stats(&growth, body), (4, 4));
    assert_eq!(stats(&growth, opposing), (2, 2));
    let mut ultimate = counselor.clone();
    ultimate.add_counter(ajani, CounterKind::Loyalty, 5);
    activate(&mut ultimate, ajani, 2, Some(Target::Card(opposing)));
    ultimate.state.players[P.index()].life = 7;
    settle_white(&mut ultimate);
    assert_eq!(ultimate.counter_count(opposing, CounterKind::PlusOne), 7);
    activate(&mut counselor, ajani, 0, None);
    settle_white(&mut counselor);
    assert_eq!(counselor.state.players[P.index()].life, 21);
}

#[test]
fn last_stand_and_lena_use_a_real_sacrifice_and_current_exact_cohort() {
    let mut stand = scenario(P);
    let enchantment = play(&mut stand, P, "Ajani's Last Stand", None);
    let victim = put(&mut stand, P, "Bear Cub", Zone::Battlefield);
    stand.move_object(victim, Zone::Graveyard);
    stand.prepare_triggers();
    pass_pair(&mut stand);
    let mut decline = stand.clone();
    act(&mut decline, Action::DeclineEffectPayment);
    assert_eq!(decline.object_view(enchantment).zone, Zone::Battlefield);
    let object = stand.object_ref(enchantment);
    act(&mut stand, Action::Sacrifice { object });
    settle_white(&mut stand);
    assert_eq!(stand.object_view(enchantment).zone, Zone::Graveyard);
    assert_eq!(factory_count(&stand, P, 11892), 1);

    let mut lena = scenario(P);
    let small = put(&mut lena, P, "Bear Cub", Zone::Battlefield);
    let large = put(&mut lena, P, "Hill Giant", Zone::Battlefield);
    let id = play(&mut lena, P, "Lena, Selfless Champion", None);
    assert_eq!(factory_count(&lena, P, 5318), 3);
    activate(&mut lena, id, 0, None);
    assert_eq!(lena.object_view(id).zone, Zone::Graveyard);
    settle_white(&mut lena);
    assert!(lena.keywords(small).contains(Keywords::INDESTRUCTIBLE));
    assert!(!lena.keywords(large).contains(Keywords::INDESTRUCTIBLE));
    let late = put(&mut lena, P, "Bear Cub", Zone::Battlefield);
    assert!(!lena.keywords(late).contains(Keywords::INDESTRUCTIBLE));
}

#[test]
fn suncleanser_removes_counters_in_both_modes_and_releases_both_restrictions() {
    for mode in [0, 1] {
        let mut game = scenario(P);
        let enemy = P.other();
        let body = put(&mut game, enemy, "Grizzly Bears", Zone::Battlefield);
        let source = put(&mut game, P, "Suncleanser", Zone::Hand);
        game.add_counter(body, CounterKind::PlusOne, 2);
        game.state.players[enemy.index()].add_player_counter(PlayerCounterKind::Energy, 3);
        cast(&mut game, source, None);
        pass_pair(&mut game);
        act(&mut game, Action::ChooseMode { mode });
        act(
            &mut game,
            Action::ChooseTarget {
                target: if mode == 0 {
                    Target::Card(body)
                } else {
                    Target::Player(enemy)
                },
            },
        );
        settle_white(&mut game);
        if mode == 0 {
            assert_eq!(game.counter_count(body, CounterKind::PlusOne), 0);
            assert!(replacements::counters_prohibited(
                &game,
                game.object_ref(body)
            ));
        } else {
            assert_eq!(
                game.state.players[enemy.index()].player_counter(PlayerCounterKind::Energy),
                0
            );
            assert!(game.player_counters_prohibited(enemy, PlayerCounterKind::Energy));
        }
        game.move_object(source, Zone::Exile);
        assert!(!replacements::counters_prohibited(
            &game,
            game.object_ref(body)
        ));
        assert!(!game.player_counters_prohibited(enemy, PlayerCounterKind::Energy));
    }
}

#[test]
fn graveyard_artifacts_and_lands_use_actual_card_and_departure_groups() {
    let mut game = scenario(P);
    let tomb = play(&mut game, P, "Desecrated Tomb", None);
    let crucible = play(&mut game, P, "Crucible of Worlds", None);
    let land = put(&mut game, P, "Plains", Zone::Graveyard);
    let spare_land = put(&mut game, P, "Forest", Zone::Graveyard);
    act(&mut game, Action::PlayLand { card: land });
    reject(&mut game, Action::PlayLand { card: spare_land });
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    assert_eq!(factory_count(&game, P, 5276), 0);
    assert_eq!(game.object_view(crucible).zone, Zone::Battlefield);

    let a = put(&mut game, P, "Field Creeper", Zone::Graveyard);
    let b = put(&mut game, P, "Bear Cub", Zone::Graveyard);
    let packbeast = put(&mut game, P, "Trusty Packbeast", Zone::Hand);
    cast(&mut game, packbeast, None);
    pass_pair(&mut game);
    reject(&mut game, target(b));
    act(&mut game, target(a));
    settle_white(&mut game);
    assert_eq!(game.object_view(a).zone, Zone::Hand);
    assert_eq!(factory_count(&game, P, 5276), 1);
    assert_eq!(game.object_view(tomb).zone, Zone::Battlefield);
    assert_eq!(game.object_view(b).zone, Zone::Graveyard);
}

#[test]
fn manalith_funds_any_color_and_scepter_spends_three_charge_counters_for_a_turn() {
    let mut game = scenario(P);
    let manalith = play(&mut game, P, "Manalith", None);
    let mut produced = game.clone();
    let before = produced.state.players[P.index()].mana;
    choose(&mut produced, |action| {
        matches!(action, Action::ActivateMana { card, production, .. }
        if *card == manalith && *production == [0, 0, 0, 0, 1, 0])
    });
    assert_eq!(produced.state.players[P.index()].mana[4], before[4] + 1);
    assert!(produced.object_view(manalith).tapped);

    let scepter = play(&mut game, P, "Magistrate's Scepter", None);
    activate(&mut game, scepter, 0, None);
    settle_white(&mut game);
    assert_eq!(game.counter_count(scepter, CounterKind::Charge), 1);
    game.state.objects[scepter as usize].tapped = false;
    let extra = Action::AnnounceActivate {
        card: scepter,
        ability: 1,
        counter_payment: Counters::of(CounterKind::Charge, 3),
    };
    reject(&mut game, extra);
    game.add_counter(scepter, CounterKind::Charge, 2);
    activate_paying_counters(
        &mut game,
        scepter,
        1,
        None,
        Counters::of(CounterKind::Charge, 3),
    );
    settle_white(&mut game);
    assert_eq!(game.counter_count(scepter, CounterKind::Charge), 0);
    assert!(game.observe(P).turn_schedule.is_some());
    assert!(game.object_view(scepter).tapped);
}

#[test]
fn equipped_combat_damage_draws_and_valiant_knight_grants_only_to_knights() {
    let mut game = scenario(P);
    let ally = put(&mut game, P, "Gallant Cavalry", Zone::Battlefield);
    let unrelated = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let knight = play(&mut game, P, "Valiant Knight", None);
    assert_eq!(stats(&game, ally), (3, 3));
    assert_eq!(stats(&game, knight), (3, 4));
    let gloves = play(&mut game, P, "Rogue's Gloves", None);
    activate(&mut game, gloves, 0, Some(Target::Card(ally)));
    settle_white(&mut game);
    activate(&mut game, knight, 0, None);
    settle_white(&mut game);
    assert!(game.keywords(knight).contains(Keywords::DOUBLE_STRIKE));
    assert!(game.keywords(ally).contains(Keywords::DOUBLE_STRIKE));
    assert!(!game.keywords(unrelated).contains(Keywords::DOUBLE_STRIKE));
    attackers(&mut game);
    act(&mut game, Action::Attack { card: ally });
    act(&mut game, Action::FinishAttackers);
    for _ in 0..30 {
        if game
            .legal_actions()
            .contains(&Action::ChooseOptional { accept: true })
        {
            break;
        }
        if game.legal_actions().contains(&Action::FinishBlockers) {
            act(&mut game, Action::FinishBlockers);
        } else {
            act(&mut game, Action::Pass);
        }
    }
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
}

#[test]
fn white_and_artifact_canonical_reprints_still_play_in_the_m19_pool() {
    for name in [
        "Ajani's Pridemate",
        "Daybreak Chaplain",
        "Diamond Mare",
        "Herald of Faith",
        "Inspired Charge",
        "Invoke the Divine",
        "Leonin Vanguard",
        "Luminous Bonds",
        "Make a Stand",
        "Marauder's Axe",
        "Mentor of the Meek",
        "Meteor Golem",
        "Resplendent Angel",
        "Revitalize",
        "Serra's Guardian",
        "Skyscanner",
        "Suspicious Bookcase",
        "Take Vengeance",
    ] {
        let definition = Card::from_name(name).unwrap();
        assert!(definition.is_supported(), "{name}");
        assert!(definition.info().oracle_id.is_some());
    }
    let mut game = scenario(P);
    let first = play(&mut game, P, "Ajani's Pridemate", None);
    let vanguard = play(&mut game, P, "Leonin Vanguard", None);
    play(&mut game, P, "Daybreak Chaplain", None);
    play(&mut game, P, "Revitalize", None);
    assert_eq!(game.counter_count(first, CounterKind::PlusOne), 1);
    attackers(&mut game);
    assert_eq!(game.counter_count(first, CounterKind::PlusOne), 2);
    assert_eq!(stats(&game, vanguard), (2, 2));
    assert_eq!(game.state.players[P.index()].life, 24);
}

#[test]
fn herald_of_faith_and_make_a_stand_keep_the_attack_and_resolution_cohorts() {
    let mut game = scenario(P);
    let herald = put(&mut game, P, "Herald of Faith", Zone::Battlefield);
    let ally = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    let late = put(&mut game, P, "Grizzly Bears", Zone::Hand);
    assert_eq!(stats(&game, herald), (4, 3));
    assert!(game.keywords(herald).contains(Keywords::FLYING));

    play(&mut game, P, "Make a Stand", None);
    for (id, expected) in [(herald, (5, 3)), (ally, (3, 2))] {
        assert_eq!(stats(&game, id), expected);
        assert!(game.keywords(id).contains(Keywords::INDESTRUCTIBLE));
    }
    assert_eq!(stats(&game, enemy), (2, 2));
    assert!(!game.keywords(enemy).contains(Keywords::INDESTRUCTIBLE));
    cast(&mut game, late, None);
    settle_white(&mut game);
    assert_eq!(stats(&game, late), (2, 2));
    assert!(!game.keywords(late).contains(Keywords::INDESTRUCTIBLE));

    attackers(&mut game);
    act(&mut game, Action::Attack { card: herald });
    act(&mut game, Action::FinishAttackers);
    settle_white(&mut game);
    assert_eq!(game.state.players[P.index()].life, 22);
    assert_eq!(game.state.players[P.other().index()].life, 20);
    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    assert_eq!(stats(&game, herald), (4, 3));
    assert!(!game.keywords(herald).contains(Keywords::INDESTRUCTIBLE));
}

#[test]
fn mentor_of_the_meek_pays_when_another_small_controlled_creature_enters() {
    let mut game = scenario(P);
    play(&mut game, P, "Mentor of the Meek", None);
    play(&mut game, P, "Hill Giant", None);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 0);

    let enemy = put(&mut game, P.other(), "Grizzly Bears", Zone::Hand);
    let mut opposing = game.clone();
    opposing.state.active = P.other();
    opposing.give_priority();
    cast(&mut opposing, enemy, None);
    settle_white(&mut opposing);
    assert_eq!(opposing.state.players[P.index()].cards_drawn_this_turn, 0);

    let little = put(&mut game, P, "Grizzly Bears", Zone::Hand);
    let top = game.top_library_card(P).unwrap();
    cast(&mut game, little, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    let request = game.observe(P).resolution_payment.unwrap();
    assert_eq!(request.cost.generic, 1);
    assert_eq!(request.cost.colored, [0; 6]);
    assert!(request.costs.is_empty());
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    assert_eq!(decline.object_view(top).zone, Zone::Library);
    choose(&mut game, |action| {
        matches!(action, Action::PayResolutionMana { .. })
    });
    assert_eq!(game.object_view(top).zone, Zone::Hand);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
}

#[test]
fn welcome_and_hoard_observe_their_own_entry_only_with_the_qualifying_type() {
    for (name, ordinary_x) in [("Ajani's Welcome", 1), ("Dragon's Hoard", 3)] {
        for x in [ordinary_x, 6] {
            let mut game = scenario(P);
            put(&mut game, P, "Maskwood Nexus", Zone::Battlefield);
            let source = put(&mut game, P, name, Zone::Graveyard);
            let dance = put(&mut game, P, "Dance of the Manse", Zone::Hand);
            act(&mut game, Action::AnnounceCast { card: dance });
            act(&mut game, Action::ChooseX { value: x });
            act(&mut game, target(source));
            if game.legal_actions().contains(&Action::FinishTargets) {
                act(&mut game, Action::FinishTargets);
            }
            pay(&mut game);
            settle_white(&mut game);
            assert_eq!(game.object_view(source).zone, Zone::Battlefield);
            assert_eq!(game.object_view(source).kinds & 1 != 0, x == 6);
            assert_eq!(game.has_subtype(source, "Dragon"), x == 6);
            assert_eq!(
                game.state.players[P.index()].life,
                20 + i128::from(name == "Ajani's Welcome" && x == 6),
                "{name} with X={x}"
            );
            assert_eq!(
                game.counter_count(source, CounterKind::Gold),
                u64::from(name == "Dragon's Hoard" && x == 6),
                "{name} with X={x}"
            );
        }
    }
}
