use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn counters(game: &Game, card: CardId) -> u64 {
    game.counter_count(card, CounterKind::PlusOne)
}

fn announced_public_object(game: &Game) -> CardId {
    game.state
        .announcing
        .as_ref()
        .unwrap()
        .item
        .source
        .unwrap()
        .id
}

fn morph(game: &mut Game, name: &str, generic: u32) -> ObjectRef {
    game.state.players[P.index()].mana = [8; 6];
    let card = put(game, P, name, Zone::Hand);
    act(game, Action::AnnounceMorph { card });
    let card = announced_public_object(game);
    act(
        game,
        Action::PayCosts {
            payment: [0, 0, 0, 0, 0, generic],
        },
    );
    settle(game);
    let object = game.object_ref(card);
    assert!(game.is_face_down(object), "{name}");
    assert_eq!(stats(game, card), (2, 2), "{name}");
    object
}

fn megamorph(game: &mut Game, object: ObjectRef, generic: u32, greens: u32) {
    game.state.players[P.index()].mana = [8; 6];
    let mut cost = ManaCost::with_symbols(generic, &[]);
    cost.colored[4] = greens;
    act(game, Action::BeginMorphFaceUp { object, cost });
    act(
        game,
        Action::PayFaceUp {
            payment: [0, 0, 0, 0, greens, generic],
        },
    );
    assert_eq!(game.object_ref(object.card), object);
    assert!(!game.is_face_down(object));
}

#[test]
fn green_megamorph_cards_reveal_their_own_exact_results() {
    let mut game = scenario(P);
    let raptor = put(&mut game, P, "Deathmist Raptor", Zone::Graveyard);
    let other_raptor = put(&mut game, Q, "Deathmist Raptor", Zone::Graveyard);
    let witness = morph(&mut game, "Segmented Krotiq", 3);
    megamorph(&mut game, witness, 6, 1);
    assert_eq!(stats(&game, witness.card), (7, 6));
    assert_eq!(counters(&game, witness.card), 1);
    passes(&mut game);
    let saved = game.clone();
    act(&mut game, Action::FinishEffectChoice);
    assert_eq!(game.object_view(raptor).zone, Zone::Graveyard);
    for face_down in [false, true] {
        let mut fork = saved.clone();
        act(&mut fork, Action::ChooseGraveyardSourceReturn { face_down });
        let result = fork.object_view(raptor);
        assert_eq!(result.zone, Zone::Battlefield);
        assert_eq!(fork.is_face_down(result.reference), face_down);
        assert_eq!(counters(&fork, raptor), 0);
        assert_eq!(result.keywords.contains(Keywords::DEATHTOUCH), !face_down);
        assert_eq!(fork.object_view(other_raptor).zone, Zone::Graveyard);
        if face_down {
            megamorph(&mut fork, result.reference, 4, 1);
            assert_eq!(stats(&fork, raptor), (4, 4));
        }
    }

    let mut game = scenario(P);
    let ambushers = put(&mut game, P, "Salt Road Ambushers", Zone::Battlefield);
    let forest = put(&mut game, P, "Forest", Zone::Graveyard);
    let wrong = put(&mut game, Q, "Forest", Zone::Graveyard);
    let den = morph(&mut game, "Den Protector", 3);
    megamorph(&mut game, den, 1, 1);
    let target = Action::ChooseTarget {
        target: Target::Card(forest),
    };
    let wrong_target = Action::ChooseTarget {
        target: Target::Card(wrong),
    };
    for _ in 0..3 {
        if game.legal_actions().contains(&target) {
            break;
        }
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    reject(&mut game, wrong_target);
    act(&mut game, target);
    settle(&mut game);
    assert_eq!(game.object_view(forest).zone, Zone::Hand);
    assert_eq!(game.object_view(wrong).zone, Zone::Graveyard);
    assert_eq!(stats(&game, den.card), (5, 4));
    assert_eq!(counters(&game, ambushers), 0);
    let small = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let equal = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    game.set_counters(equal, Counters::of(CounterKind::PlusOne, 3));
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    game.state.objects[den.card as usize].summoning_sick = false;
    act(&mut game, Action::Attack { card: den.card });
    act(&mut game, Action::FinishAttackers);
    passes(&mut game);
    reject(
        &mut game,
        Action::Block {
            blocker: small,
            attacker: den.card,
        },
    );
    act(
        &mut game,
        Action::Block {
            blocker: equal,
            attacker: den.card,
        },
    );
}

#[test]
fn shield_bearer_and_herdchaser_distinguish_other_creature_recipients() {
    let mut game = scenario(P);
    let own_dragon = put(&mut game, P, "Herdchaser Dragon", Zone::Battlefield);
    let enemy_dragon = put(&mut game, Q, "Herdchaser Dragon", Zone::Battlefield);
    let guard = morph(&mut game, "Guardian Shield-Bearer", 3);
    megamorph(&mut game, guard, 3, 1);
    for invalid in [guard.card, enemy_dragon] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(invalid),
            },
        );
    }
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(own_dragon),
        },
    );
    settle(&mut game);
    assert_eq!(stats(&game, guard.card), (3, 2));
    assert_eq!(counters(&game, own_dragon), 1);
    let herdchaser = morph(&mut game, "Herdchaser Dragon", 3);
    megamorph(&mut game, herdchaser, 5, 2);
    settle(&mut game);
    let dragon = game.object_view(herdchaser.card);
    assert_eq!(stats(&game, herdchaser.card), (4, 4));
    assert!(
        dragon
            .keywords
            .contains(Keywords::FLYING.union(Keywords::TRAMPLE))
    );
    assert_eq!(counters(&game, own_dragon), 2);
    assert_eq!(counters(&game, enemy_dragon), 0);
    assert_eq!(counters(&game, guard.card), 1);
}

#[test]
fn obscuring_aether_is_a_face_down_discount_until_its_own_turn_down() {
    let mut game = scenario(P);
    let aether = put(&mut game, P, "Obscuring Aether", Zone::Battlefield);
    let source = game.object_ref(aether);
    let _ = morph(&mut game, "Segmented Krotiq", 2);
    choose(
        &mut game,
        |action| matches!(action, Action::Activate { card, .. } | Action::AnnounceActivate { card, .. } if *card == aether),
    );
    if game.state.announcing.is_some() {
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(game.object_ref(aether), source);
    assert_eq!(stats(&game, aether), (2, 2));
    assert!(game.is_face_down(source));
    let witness = put(&mut game, P, "Segmented Krotiq", Zone::Hand);
    game.state.players[P.index()].mana = [0, 0, 0, 0, 0, 2];
    reject(&mut game, Action::AnnounceMorph { card: witness });
    game.state.players[P.index()].mana[5] = 3;
    act(&mut game, Action::AnnounceMorph { card: witness });
}

#[test]
fn scaleguard_receives_one_entry_counter_for_either_dragon_witness() {
    for (controlled, reveal) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut game = scenario(P);
        if controlled {
            put(&mut game, P, "Herdchaser Dragon", Zone::Battlefield);
        }
        let dragon = put(&mut game, P, "Herdchaser Dragon", Zone::Hand);
        let sentinel = put(&mut game, P, "Scaleguard Sentinels", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: sentinel });
        act(&mut game, Action::ChooseCastBehold { pay: reveal });
        pay(&mut game);
        if reveal {
            choose(&mut game, |action| {
                matches!(action, Action::ChooseCastCost { .. })
            });
            let object = game.object_ref(dragon);
            assert!(!game.observe(Q).known_hand.contains(&object));
            act(&mut game, Action::ChooseBeholdCost { object });
            assert!(game.observe(Q).known_hand.contains(&object));
        }
        settle(&mut game);
        assert_eq!(counters(&game, sentinel), u64::from(controlled || reveal));
    }
}

fn fund(game: &mut Game, player: Player) {
    game.state.players[player.index()].mana = [8; 6];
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
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn modal(game: &mut Game, spell: CardId, modes: &[u16], targets: &[Target]) {
    act(game, Action::AnnounceCast { card: spell });
    for &mode in modes {
        act(game, Action::ChooseMode { mode });
    }
    for &target in targets {
        act(game, Action::ChooseTarget { target });
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    pay(game);
}

#[test]
fn bolster_cards_apply_their_printed_amounts_and_follow_up_after_placement() {
    let mut game = scenario(P);
    let first = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, Q, "Llanowar Elves", Zone::Battlefield);
    let gift = put(&mut game, P, "Dromoka's Gift", Zone::Hand);
    cast(&mut game, gift, None);
    passes(&mut game);
    let wrong = game.object_ref(other);
    reject(&mut game, Action::ChooseEffectObject { object: wrong });
    let recipient = game.object_ref(first);
    act(&mut game, Action::ChooseEffectObject { object: recipient });
    assert_eq!(counters(&game, first), 4);
    assert_eq!(counters(&game, second), 0);

    let flyer = put(&mut game, Q, "Serra Angel", Zone::Battlefield);
    let feast = put(&mut game, P, "Pinion Feast", Zone::Hand);
    fund(&mut game, P);
    let mut stale = game.clone();
    cast(&mut stale, feast, Some(Target::Card(flyer)));
    stale.move_object(flyer, Zone::Exile);
    settle(&mut stale);
    assert_eq!(counters(&stale, second), 0);
    cast(&mut game, feast, Some(Target::Card(flyer)));
    settle(&mut game);
    assert_eq!(game.object_view(flyer).zone, Zone::Graveyard);
    assert_eq!(counters(&game, second), 2);

    let scavenger = put(&mut game, P, "Sandsteppe Scavenger", Zone::Hand);
    fund(&mut game, P);
    cast(&mut game, scavenger, None);
    settle(&mut game);
    assert_eq!(stats(&game, scavenger), (4, 4));
    let small = put(&mut game, P, "Llanowar Elves", Zone::Battlefield);
    let untouched = put(&mut game, P, "Aegis Turtle", Zone::Battlefield);
    let touch = put(&mut game, P, "Sunbringer's Touch", Zone::Hand);
    put(&mut game, P, "Forest", Zone::Hand);
    put(&mut game, P, "Plains", Zone::Hand);
    fund(&mut game, P);
    cast(&mut game, touch, None);
    settle(&mut game);
    assert_eq!(counters(&game, small), 2);
    for card in [first, second, scavenger, small] {
        assert!(game.keywords(card).contains(Keywords::TRAMPLE));
    }
    assert!(!game.keywords(untouched).contains(Keywords::TRAMPLE));
    assert_eq!(counters(&game, untouched), 0);
    assert!(!game.keywords(other).contains(Keywords::TRAMPLE));
}

#[test]
fn quartermasters_pay_a_counter_and_servant_transfers_its_death_snapshot() {
    let mut game = scenario(P);
    let recipient = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let quartermasters = put(&mut game, P, "Salt Road Quartermasters", Zone::Hand);
    let servant = put(&mut game, P, "Servant of the Scale", Zone::Hand);
    cast(&mut game, quartermasters, None);
    settle(&mut game);
    assert_eq!(stats(&game, quartermasters), (3, 3));
    cast(&mut game, servant, None);
    settle(&mut game);
    assert_eq!(stats(&game, servant), (1, 1));
    act(
        &mut game,
        Action::AnnounceActivate {
            card: quartermasters,
            ability: 0,
            counter_payment: Counters::of(CounterKind::PlusOne, 1),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(servant),
        },
    );
    pay(&mut game);
    assert_eq!(counters(&game, quartermasters), 1);
    assert_eq!(counters(&game, servant), 1);
    settle(&mut game);
    assert_eq!(counters(&game, servant), 2);
    let shock = put(&mut game, P, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Card(servant)));
    passes(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(recipient),
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(servant).zone, Zone::Graveyard);
    assert_eq!(counters(&game, recipient), 2);
    assert_eq!(counters(&game, enemy), 0);
}

#[test]
fn formidable_bear_arynx_and_shaman_check_live_power_and_resolve_their_own_effects() {
    let mut game = scenario(P);
    let bear = put(&mut game, P, "Dragon-Scarred Bear", Zone::Battlefield);
    let reject_activation = Action::AnnounceActivate {
        card: bear,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut game, reject_activation);
    let arynx = put(&mut game, P, "Lurking Arynx", Zone::Battlefield);
    put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let blocker = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    activate(&mut game, bear, 0, None);
    settle(&mut game);
    let shock = put(&mut game, P, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Card(bear)));
    settle(&mut game);
    assert_eq!(game.object_view(bear).zone, Zone::Battlefield);
    assert!(game.object_view(bear).tapped);
    assert_eq!(game.object_view(bear).damage, 0);
    activate(&mut game, arynx, 0, Some(Target::Card(blocker)));
    settle(&mut game);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: arynx });
    act(&mut game, Action::FinishAttackers);
    passes(&mut game);
    reject(&mut game, Action::FinishBlockers);
    act(
        &mut game,
        Action::Block {
            attacker: arynx,
            blocker,
        },
    );
    act(&mut game, Action::FinishBlockers);

    let mut game = scenario(P);
    let shaman = put(&mut game, P, "Shaman of Forgotten Ways", Zone::Battlefield);
    put(&mut game, P, "Colossal Dreadmaw", Zone::Battlefield);
    put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    activate(&mut game, shaman, 1, None);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 2);
    assert_eq!(game.state.players[Q.index()].life, 1);
    assert!(game.object_view(shaman).tapped);
    let mut mana = scenario(P);
    let shaman = put(&mut mana, P, "Shaman of Forgotten Ways", Zone::Battlefield);
    let bolt = put(&mut mana, P, "Lightning Bolt", Zone::Hand);
    let elf = put(&mut mana, P, "Llanowar Elves", Zone::Hand);
    mana.state.players[P.index()].mana = [0; 6];
    let output = [0, 0, 0, 1, 1, 0];
    choose(&mut mana, |action| {
        matches!(action,
        Action::ActivateMana { card, production: produced, .. } if *card == shaman && *produced == output)
    });
    reject(&mut mana, Action::AnnounceCast { card: bolt });
    cast(&mut mana, elf, None);
    settle(&mut mana);
    assert_eq!(mana.object_view(elf).zone, Zone::Battlefield);
}

#[test]
fn vegetation_only_searches_basic_lands_and_enters_exact_tapped_cards() {
    let mut game = scenario(P);
    let first = put(&mut game, P, "Plains", Zone::Library);
    let second = put(&mut game, P, "Island", Zone::Library);
    let dual = put(&mut game, P, "Hallowed Fountain", Zone::Library);
    let vegetation = put(&mut game, P, "Explosive Vegetation", Zone::Hand);
    cast(&mut game, vegetation, None);
    passes(&mut game);
    assert!(game.observe(Q).search_choice.is_none());
    reject(&mut game, Action::ChooseSearch { card: dual });
    let rng = game.state.rng;
    let mut zero = game.clone();
    act(&mut zero, Action::FinishSearch);
    assert_ne!(zero.state.rng, rng);
    for card in [first, second] {
        act(&mut game, Action::ChooseSearch { card });
    }
    act(&mut game, Action::FinishSearch);
    for card in [first, second] {
        assert_eq!(game.object_view(card).zone, Zone::Battlefield);
        assert!(game.object_view(card).tapped);
    }
    assert_eq!(game.object_view(dual).zone, Zone::Library);
}

#[test]
fn sight_snapshots_toughness_and_press_preserves_its_remaining_target() {
    let mut game = scenario(P);
    let first = put(&mut game, P, "Colossal Dreadmaw", Zone::Battlefield);
    let second = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let opponent = put(&mut game, Q, "Aegis Turtle", Zone::Battlefield);
    put(&mut game, P, "Sight of the Scalelords", Zone::Battlefield);
    game.begin_step(Step::BeginCombat);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(stats(&game, first), (8, 8));
    assert!(game.keywords(first).contains(Keywords::VIGILANCE));
    assert_eq!(stats(&game, second), (2, 2));
    assert!(!game.keywords(opponent).contains(Keywords::VIGILANCE));
    let press = put(&mut game, P, "Press the Advantage", Zone::Hand);
    fund(&mut game, P);
    act(&mut game, Action::AnnounceCast { card: press });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(second),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(second),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(opponent),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    game.move_object(opponent, Zone::Exile);
    settle(&mut game);
    assert_eq!(stats(&game, second), (4, 4));
    assert!(game.keywords(second).contains(Keywords::TRAMPLE));
    assert!(!game.keywords(second).contains(Keywords::VIGILANCE));
}

#[test]
fn display_checks_color_and_creature_type_and_can_protect_an_existing_target() {
    let mut game = scenario(P);
    let own = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let enchantment = put(&mut game, Q, "Phyrexian Arena", Zone::Battlefield);
    let creature = put(&mut game, Q, "Air Elemental", Zone::Battlefield);
    let spell = put(&mut game, P, "Display of Dominance", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseMode { mode: 0 });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enchantment),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(enchantment).zone, Zone::Graveyard);

    let unsummon = put(&mut game, Q, "Unsummon", Zone::Hand);
    let display = put(&mut game, P, "Display of Dominance", Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, unsummon, Some(Target::Card(own)));
    act(&mut game, Action::Pass);
    modal(&mut game, display, &[1], &[]);
    settle(&mut game);
    assert_eq!(game.object_view(own).zone, Zone::Battlefield);

    let bolt = put(&mut game, Q, "Lightning Bolt", Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, bolt, Some(Target::Card(own)));
    settle(&mut game);
    assert_eq!(game.object_view(own).zone, Zone::Graveyard);
}

#[test]
fn revealing_wind_privately_views_attackers_but_not_bench_and_fogs_either_choice() {
    let mut game = scenario(Q);
    let attacker = put(&mut game, Q, "Den Protector", Zone::Hand);
    let bench = put(&mut game, Q, "Segmented Krotiq", Zone::Hand);
    let [attacker, bench] = [attacker, bench].map(|card| {
        act(&mut game, Action::AnnounceMorph { card });
        let public = announced_public_object(&game);
        pay(&mut game);
        settle(&mut game);
        public
    });
    let forest = put(&mut game, P, "Forest", Zone::Battlefield);
    let island = put(&mut game, P, "Island", Zone::Battlefield);
    let plains = put(&mut game, P, "Plains", Zone::Battlefield);
    let wind = put(&mut game, P, "Revealing Wind", Zone::Hand);
    game.state.objects[attacker as usize].summoning_sick = false;
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    passes(&mut game);
    act(&mut game, Action::FinishBlockers);
    if game.actor() != Some(P) {
        act(&mut game, Action::Pass);
    }
    for card in [forest, island, plains] {
        act(&mut game, Action::TapMana { card });
    }
    cast(&mut game, wind, None);
    passes(&mut game);
    for accept in [false, true] {
        let mut branch = game.clone();
        let public_reveals = branch.observe(Q).zone_reveals.len();
        act(&mut branch, Action::ChooseOptional { accept });
        let seen = branch.observe(P).face_down_permanents;
        for card in [attacker, bench] {
            let row = seen.iter().find(|row| row.object.card == card).unwrap();
            assert_eq!(row.underlying.is_some(), accept && card == attacker);
        }
        assert_eq!(branch.observe(Q).zone_reveals.len(), public_reveals);
        passes(&mut branch);
        assert_eq!(branch.state.players[P.index()].life, 20);
    }
}
