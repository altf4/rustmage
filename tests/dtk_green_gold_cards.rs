use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn finish_library_if_offered(game: &mut Game) {
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(game, Action::FinishLibrarySelection);
    }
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

fn cast_creature(game: &mut Game, name: &str) -> CardId {
    fund(game, P);
    let card = put(game, P, name, Zone::Hand);
    cast(game, card, None);
    passes(game);
    card
}

#[test]
fn atarka_splits_five_damage_and_never_reassigns_a_lost_share() {
    let mut game = scenario(P);
    let own = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let first = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, Q, "Serra Angel", Zone::Battlefield);
    let atarka = cast_creature(&mut game, "Dragonlord Atarka");
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(own),
        },
    );
    let mut zero = game.clone();
    act(&mut zero, Action::FinishTargets);
    settle(&mut zero);
    assert_eq!(zero.object_view(first).damage, 0);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(first),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(second),
        },
    );
    act(&mut game, Action::FinishTargets);
    act(&mut game, Action::AllocateTargetAmount { amount: 2 });
    if game
        .legal_actions()
        .contains(&Action::AllocateTargetAmount { amount: 3 })
    {
        act(&mut game, Action::AllocateTargetAmount { amount: 3 });
    }
    game.move_object(first, Zone::Exile);
    settle(&mut game);
    assert_eq!(game.object_view(second).damage, 3);
    assert_eq!(stats(&game, atarka), (8, 8));
    assert!(
        game.keywords(atarka)
            .contains(Keywords::FLYING.union(Keywords::TRAMPLE))
    );
}

#[test]
fn dromoka_cannot_be_countered_and_closes_opposing_casts_only_on_its_turn() {
    let mut game = scenario(P);
    let dragon = put(&mut game, P, "Dragonlord Dromoka", Zone::Hand);
    let counter = put(&mut game, Q, "Counterspell", Zone::Hand);
    let bolt = put(&mut game, Q, "Lightning Bolt", Zone::Hand);
    cast(&mut game, dragon, None);
    act(&mut game, Action::Pass);
    cast(&mut game, counter, Some(Target::Spell(dragon)));
    settle(&mut game);
    assert_eq!(game.object_view(dragon).zone, Zone::Battlefield);
    assert!(
        game.keywords(dragon)
            .contains(Keywords::FLYING.union(Keywords::LIFELINK))
    );
    act(&mut game, Action::Pass);
    reject(&mut game, Action::AnnounceCast { card: bolt });
    game.change_controller(game.object_ref(dragon), Q);
    cast(&mut game, bolt, Some(Target::Player(P)));
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 17);
}

#[test]
fn kolaghan_grants_live_haste_and_charges_only_the_actual_caster_with_the_matching_name() {
    let mut game = scenario(Q);
    let dragon = put(&mut game, P, "Dragonlord Kolaghan", Zone::Battlefield);
    let ally = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    assert!(game.keywords(ally).contains(Keywords::HASTE));
    assert!(
        game.keywords(dragon)
            .contains(Keywords::FLYING.union(Keywords::HASTE))
    );
    let other = put(&mut game, Q, "Bear Cub", Zone::Hand);
    let witness = put(&mut game, Q, "Bear Cub", Zone::Graveyard);
    let foreign = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    let unrelated = put(&mut game, Q, "Grizzly Bears", Zone::Hand);
    cast(&mut game, unrelated, None);
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 20);
    assert_eq!(game.object_view(foreign).zone, Zone::Graveyard);
    cast(&mut game, other, None);
    game.move_object(witness, Zone::Exile);
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 10);
    game.change_controller(game.object_ref(dragon), Q);
    assert!(!game.keywords(ally).contains(Keywords::HASTE));
    assert!(game.keywords(other).contains(Keywords::HASTE));
}

fn attack_unblocked(game: &mut Game, attacker: CardId) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(game, Action::Attack { card: attacker });
    act(game, Action::FinishAttackers);
    passes(game);
    act(game, Action::FinishBlockers);
    passes(game);
}

#[test]
fn ojutai_loses_hexproof_on_attack_and_privately_takes_one_of_three() {
    let mut game = scenario(P);
    let dragon = put(&mut game, P, "Dragonlord Ojutai", Zone::Battlefield);
    let secret = ["Island", "Plains", "Opt"].map(|name| put(&mut game, P, name, Zone::Library));
    assert!(game.keywords(dragon).contains(Keywords::HEXPROOF));
    attack_unblocked(&mut game, dragon);
    assert!(!game.keywords(dragon).contains(Keywords::HEXPROOF));
    assert_eq!(game.state.players[Q.index()].life, 15);
    passes(&mut game);
    let before = game.observe(Q);
    assert!(before.library_selection.is_none());
    assert!(!before.objects.iter().any(|row| secret.contains(&row.id)));
    act(&mut game, Action::SelectLibrary { card: secret[1] });
    finish_library_if_offered(&mut game);
    for card in [secret[2], secret[0]] {
        if game
            .legal_actions()
            .contains(&Action::OrderLibraryBottom { card })
        {
            act(&mut game, Action::OrderLibraryBottom { card });
        }
    }
    settle(&mut game);
    assert_eq!(game.object_view(secret[1]).zone, Zone::Hand);
    assert_eq!(
        game.state.players[P.index()].library[0..2],
        [secret[0], secret[2]]
    );
    assert!(
        !game
            .observe(Q)
            .objects
            .iter()
            .any(|row| secret.contains(&row.id))
    );
}

#[test]
fn silumgar_controls_a_planeswalker_until_silumgar_changes_controllers() {
    let mut game = scenario(P);
    let walker = put(&mut game, Q, "Gideon, Ally of Zendikar", Zone::Battlefield);
    game.add_counter(walker, CounterKind::Loyalty, 4);
    let dragon = cast_creature(&mut game, "Dragonlord Silumgar");
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(walker),
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(walker).controller, P);
    assert!(
        game.keywords(dragon)
            .contains(Keywords::FLYING.union(Keywords::DEATHTOUCH))
    );
    let steal = put(&mut game, Q, "Turn Against", Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, steal, Some(Target::Card(dragon)));
    settle(&mut game);
    assert_eq!(game.object_view(dragon).controller, Q);
    assert_eq!(game.object_view(walker).controller, Q);

    let reclaim = put(&mut game, P, "Turn Against", Zone::Hand);
    fund(&mut game, P);
    cast(&mut game, reclaim, Some(Target::Card(dragon)));
    settle(&mut game);
    assert_eq!(game.object_view(dragon).controller, P);
    assert_eq!(game.object_view(walker).controller, Q);
}

#[test]
fn regent_delays_exact_fighter_counters_and_scalelord_uses_actual_placement() {
    let mut game = scenario(P);
    let lord = put(&mut game, P, "Enduring Scalelord", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let regent = cast_creature(&mut game, "Foe-Razer Regent");
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    passes(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    settle(&mut game);
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(game.object_view(regent).damage, 2);
    assert_eq!(counters(&game, regent), 0);
    game.state.step = Step::Main2;
    game.give_priority();
    passes(&mut game);
    assert_eq!(game.state.step, Step::End);
    passes(&mut game);
    assert_eq!(counters(&game, regent), 2);
    passes(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    settle(&mut game);
    assert_eq!(counters(&game, lord), 1);
    assert!(game.keywords(lord).contains(Keywords::FLYING));
    assert!(game.keywords(regent).contains(Keywords::FLYING));
}

#[test]
fn harbinger_hits_nonflyers_or_other_flyers_and_skywise_untaps_on_noncreature_cast() {
    let mut game = scenario(P);
    let harbinger = put(&mut game, P, "Harbinger of the Hunt", Zone::Battlefield);
    let skywise = put(&mut game, P, "Pristine Skywise", Zone::Battlefield);
    let ground = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let flyer = put(&mut game, Q, "Serra Angel", Zone::Battlefield);
    game.state.objects[skywise as usize].tapped = true;
    activate(&mut game, harbinger, 0, None);
    settle(&mut game);
    assert_eq!(game.object_view(ground).damage, 1);
    assert_eq!(game.object_view(flyer).damage, 0);
    activate(&mut game, harbinger, 1, None);
    settle(&mut game);
    assert_eq!(game.object_view(ground).damage, 1);
    assert_eq!(game.object_view(skywise).damage, 1);
    assert_eq!(game.object_view(flyer).damage, 1);
    assert_eq!(game.object_view(harbinger).damage, 0);
    assert!(game.object_view(skywise).tapped);
    let spell = put(&mut game, P, "Shock", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(ground)));
    passes(&mut game);
    assert!(!game.object_view(skywise).tapped);
    act(&mut game, Action::ChooseKeyword { index: 3 });
    settle(&mut game);
    assert!(
        game.keywords(skywise)
            .contains(Keywords::FLYING.union(Keywords::PROTECTION_RED))
    );
    assert_eq!(game.object_view(ground).zone, Zone::Graveyard);
}

#[test]
fn necromaster_requires_payment_for_its_exact_zombie_and_mill() {
    let mut game = scenario(P);
    let dragon = put(&mut game, P, "Necromaster Dragon", Zone::Battlefield);
    let [first, second] = ["Island", "Opt"].map(|name| put(&mut game, Q, name, Zone::Library));
    attack_unblocked(&mut game, dragon);
    fund(&mut game, P);
    passes(&mut game);
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineResolutionMana);
    assert_eq!(declined.object_view(first).zone, Zone::Library);
    choose(&mut game, |action| {
        matches!(action, Action::PayResolutionMana { .. })
    });
    settle(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
    assert_eq!(game.object_view(second).zone, Zone::Graveyard);
    let observation = game.observe(P);
    let zombie = observation
        .objects
        .iter()
        .find(|row| row.zone == Zone::Battlefield && row.has_subtype("Zombie"))
        .unwrap();
    assert_eq!(
        (
            zombie.controller,
            zombie.power,
            zombie.toughness,
            zombie.colors
        ),
        (P, 2, 2, colors::BLACK)
    );
}

#[test]
fn deathfang_only_observes_own_creature_sacrifices_and_warkite_returns_the_chosen_entrant() {
    let mut game = scenario(P);
    let deathfang = put(&mut game, P, "Ruthless Deathfang", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let victim = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    let expensive = put(&mut game, P, "Serra Angel", Zone::Hand);
    cast_creature(&mut game, "Swift Warkite");
    passes(&mut game);
    let choose_entrant = |game: &Game, card| Action::ChooseEffectObject {
        object: game.object_ref(card),
    };
    let wrong = choose_entrant(&game, expensive);
    reject(&mut game, wrong);
    let exact = choose_entrant(&game, victim);
    act(&mut game, exact);
    settle(&mut game);
    assert!(game.keywords(victim).contains(Keywords::HASTE));
    let mut paid = game.clone();
    let outlet = put(&mut paid, P, "Viscera Seer", Zone::Battlefield);
    activate(&mut paid, outlet, 0, None);
    let object = paid.object_ref(victim);
    act(&mut paid, Action::ChooseAdditionalCost { object });
    if matches!(paid.state.pending, Pending::PayCosts { .. }) {
        pay(&mut paid);
    }
    act(
        &mut paid,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    passes(&mut paid);
    let object = paid.object_ref(enemy);
    if paid.legal_actions().contains(&Action::Sacrifice { object }) {
        act(&mut paid, Action::Sacrifice { object });
    }
    assert_eq!(paid.object_view(enemy).zone, Zone::Graveyard);
    assert!(paid.keywords(deathfang).contains(Keywords::FLYING));
    game.state.step = Step::Main2;
    game.give_priority();
    passes(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Hand);
    assert_eq!(game.object_view(enemy).zone, Zone::Battlefield);
}

#[test]
fn dromokas_command_preserves_mode_order_and_shields_only_the_bound_spell() {
    let mut game = scenario(Q);
    let own = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let rival = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let enchantment = put(&mut game, Q, "Phyrexian Arena", Zone::Battlefield);
    let shock = put(&mut game, Q, "Shock", Zone::Hand);
    let command = put(&mut game, P, "Dromoka's Command", Zone::Hand);
    cast(&mut game, shock, Some(Target::Card(own)));
    act(&mut game, Action::Pass);
    let mut shield = game.clone();
    modal(
        &mut shield,
        command,
        &[0],
        &[Target::Spell(shock), Target::Player(Q)],
    );
    passes(&mut shield);
    let object = shield.object_ref(enchantment);
    if shield
        .legal_actions()
        .contains(&Action::Sacrifice { object })
    {
        act(&mut shield, Action::Sacrifice { object });
    }
    settle(&mut shield);
    assert_eq!(shield.object_view(enchantment).zone, Zone::Graveyard);
    assert_eq!(shield.object_view(own).damage, 0);

    modal(
        &mut game,
        command,
        &[5],
        &[Target::Card(own), Target::Card(own), Target::Card(rival)],
    );
    passes(&mut game);
    assert_eq!(counters(&game, own), 1);
    assert_eq!(game.object_view(rival).zone, Zone::Graveyard);
    assert_eq!(game.object_view(own).zone, Zone::Battlefield);
    assert_eq!(game.object_view(own).damage, 2);
    settle(&mut game);
    assert_eq!(game.object_view(own).zone, Zone::Graveyard);
}

#[test]
fn kolaghans_command_returns_before_discard_and_resolves_a_surviving_damage_mode() {
    let mut game = scenario(P);
    let command = put(&mut game, P, "Kolaghan's Command", Zone::Hand);
    let returned = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    modal(
        &mut game,
        command,
        &[0],
        &[Target::Card(returned), Target::Player(P)],
    );
    passes(&mut game);
    assert_eq!(game.object_view(returned).zone, Zone::Hand);
    act(&mut game, Action::Discard { card: returned });
    settle(&mut game);
    assert_eq!(game.object_view(returned).zone, Zone::Graveyard);
    let artifact = put(&mut game, Q, "Bone Saw", Zone::Battlefield);
    let next = put(&mut game, P, "Kolaghan's Command", Zone::Hand);
    let mut stale = game.clone();
    modal(
        &mut stale,
        next,
        &[5],
        &[Target::Card(artifact), Target::Player(Q)],
    );
    stale.move_object(artifact, Zone::Exile);
    settle(&mut stale);
    assert_eq!(stale.state.players[Q.index()].life, 18);
    modal(
        &mut game,
        next,
        &[5],
        &[Target::Card(artifact), Target::Player(Q)],
    );
    settle(&mut game);
    assert_eq!(game.object_view(artifact).zone, Zone::Graveyard);
    assert_eq!(game.state.players[Q.index()].life, 18);
}

#[path = "support/bestow.rs"]
mod bestow;

#[test]
fn ojutais_and_silumgars_commands_use_the_bestow_spells_effective_type() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Ivy Elemental").unwrap(), &bestow::CREATURE),
        (Card::from_catalogue_id(7560), &bestow::AURA),
    ]);
    for aura in [false, true] {
        let mut game = scenario(Q);
        let spell = put(&mut game, Q, "Ivy Elemental", Zone::Hand);
        let host = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
        let ojutai = put(&mut game, P, "Ojutai's Command", Zone::Hand);
        let silumgar = put(&mut game, P, "Silumgar's Command", Zone::Hand);
        if aura {
            let object = game.object_ref(spell);
            act(
                &mut game,
                Action::AnnouncePrintedManaAlternative {
                    object,
                    face: CastFace::Bestow,
                    cost: bestow::BESTOW_COST,
                    flash_surcharge: false,
                    origin: PaidCastOrigin::Ordinary,
                },
            );
            act(&mut game, Action::ChooseX { value: 1 });
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(host),
                },
            );
            pay(&mut game);
        } else {
            act(&mut game, Action::AnnounceCast { card: spell });
            act(&mut game, Action::ChooseX { value: 1 });
            pay(&mut game);
        }
        act(&mut game, Action::Pass);
        let walker = put(&mut game, Q, "Gideon, Ally of Zendikar", Zone::Battlefield);
        game.add_counter(walker, CounterKind::Loyalty, 4);
        let mut other = game.clone();
        act(
            &mut other,
            Action::AnnounceCast {
                card: if aura { ojutai } else { silumgar },
            },
        );
        reject(
            &mut other,
            Action::ChooseMode {
                mode: if aura { 3 } else { 2 },
            },
        );
        if aura {
            modal(
                &mut game,
                silumgar,
                &[2],
                &[Target::Spell(spell), Target::Card(walker)],
            );
            settle(&mut game);
            assert_eq!(game.object_view(walker).zone, Zone::Graveyard);
        } else {
            modal(&mut game, ojutai, &[3], &[Target::Spell(spell)]);
            settle(&mut game);
            assert_eq!(game.state.players[P.index()].life, 24);
        }
        assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    }
    let mut game = scenario(P);
    let small = put(&mut game, P, "Bear Cub", Zone::Graveyard);
    let large = put(&mut game, P, "Hill Giant", Zone::Graveyard);
    let top = put(&mut game, P, "Island", Zone::Library);
    let command = put(&mut game, P, "Ojutai's Command", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: command });
    act(&mut game, Action::ChooseMode { mode: 2 });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(large),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(small),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(small).zone, Zone::Battlefield);
    assert_eq!(game.object_view(top).zone, Zone::Hand);

    let bounce = put(&mut game, Q, "Serra Angel", Zone::Battlefield);
    let shrink = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let command = put(&mut game, P, "Silumgar's Command", Zone::Hand);
    fund(&mut game, P);
    modal(
        &mut game,
        command,
        &[3],
        &[Target::Card(bounce), Target::Card(shrink)],
    );
    settle(&mut game);
    assert_eq!(game.object_view(bounce).zone, Zone::Hand);
    assert_eq!(game.object_view(shrink).zone, Zone::Graveyard);
}

#[test]
fn narset_draws_selectively_grants_one_hand_spell_rebound_and_creates_its_cast_ban() {
    let mut game = scenario(P);
    let narset = cast_creature(&mut game, "Narset Transcendent");
    assert_eq!(game.counter_count(narset, CounterKind::Loyalty), 6);
    let top = put(&mut game, P, "Shock", Zone::Library);
    let mut gain = game.clone();
    activate(&mut gain, narset, 0, None);
    passes(&mut gain);
    assert!(gain.observe(Q).library_selection.is_none());
    act(&mut gain, Action::SelectLibrary { card: top });
    finish_library_if_offered(&mut gain);
    settle(&mut gain);
    assert_eq!(gain.object_view(top).zone, Zone::Hand);
    assert_eq!(gain.counter_count(narset, CounterKind::Loyalty), 7);
    let mut ineligible = game.clone();
    let land = put(&mut ineligible, P, "Island", Zone::Library);
    activate(&mut ineligible, narset, 0, None);
    passes(&mut ineligible);
    finish_library_if_offered(&mut ineligible);
    settle(&mut ineligible);
    assert_eq!(ineligible.top_library_card(P), Some(land));

    let mut rebound = game.clone();
    activate(&mut rebound, narset, 1, None);
    settle(&mut rebound);
    let creature = put(&mut rebound, P, "Grizzly Bears", Zone::Hand);
    cast(&mut rebound, creature, None);
    settle(&mut rebound);
    let first = put(&mut rebound, P, "Shock", Zone::Hand);
    let second = put(&mut rebound, P, "Shock", Zone::Hand);
    cast(&mut rebound, first, Some(Target::Player(Q)));
    settle(&mut rebound);
    cast(&mut rebound, second, Some(Target::Player(Q)));
    settle(&mut rebound);
    assert_eq!(rebound.object_view(first).zone, Zone::Exile);
    assert_eq!(rebound.object_view(second).zone, Zone::Graveyard);

    game.add_counter(narset, CounterKind::Loyalty, 3);
    activate(&mut game, narset, 2, None);
    settle(&mut game);
    let own = game.observe(P);
    assert!(
        own.objects
            .iter()
            .any(|row| row.zone == Zone::Command && row.card == Card::from_catalogue_id(19041))
    );
    let burn = put(&mut game, Q, "Lightning Bolt", Zone::Hand);
    let morph = put(&mut game, Q, "Den Protector", Zone::Hand);
    game.state.active = Q;
    game.give_priority();
    reject(&mut game, Action::AnnounceCast { card: burn });
    assert!(
        game.legal_actions()
            .contains(&Action::AnnounceMorph { card: morph })
    );
    cast(&mut game, morph, None);
    settle(&mut game);
    assert_eq!(game.object_view(morph).zone, Zone::Battlefield);
}

#[test]
fn sarkhan_draws_then_adds_colored_mana_creates_the_dragon_and_searches_only_dragon_creatures() {
    let mut game = scenario(P);
    let sarkhan = cast_creature(&mut game, "Sarkhan Unbroken");
    assert_eq!(game.counter_count(sarkhan, CounterKind::Loyalty), 4);
    let top = put(&mut game, P, "Island", Zone::Library);
    let mut plus = game.clone();
    activate(&mut plus, sarkhan, 0, None);
    passes(&mut plus);
    assert_eq!(plus.object_view(top).zone, Zone::Hand);
    let pool = plus.state.players[P.index()].mana;
    act(
        &mut plus,
        Action::ChooseMana {
            production: [0, 1, 0, 0, 0, 0],
        },
    );
    settle(&mut plus);
    assert_eq!(plus.state.players[P.index()].mana[1], pool[1] + 1);

    let mut spawn = game.clone();
    activate(&mut spawn, sarkhan, 1, None);
    settle(&mut spawn);
    let observation = spawn.observe(P);
    let token = observation
        .objects
        .iter()
        .find(|row| row.zone == Zone::Battlefield && row.has_subtype("Dragon"))
        .unwrap();
    assert_eq!(
        (token.power, token.toughness, token.colors),
        (4, 4, colors::RED)
    );
    assert!(token.keywords.contains(Keywords::FLYING));
    let dragon = put(&mut game, P, "Herdchaser Dragon", Zone::Library);
    let other = put(&mut game, P, "Grizzly Bears", Zone::Library);
    game.add_counter(sarkhan, CounterKind::Loyalty, 4);
    activate(&mut game, sarkhan, 2, None);
    passes(&mut game);
    reject(&mut game, Action::ChooseSearch { card: other });
    act(&mut game, Action::ChooseSearch { card: dragon });
    act(&mut game, Action::FinishSearch);
    settle(&mut game);
    assert_eq!(game.object_view(dragon).zone, Zone::Battlefield);
    assert_eq!(game.object_view(other).zone, Zone::Library);
}
