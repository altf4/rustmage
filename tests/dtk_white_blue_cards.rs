//! Card-level wiring for Dragons of Tarkir white and blue mechanics.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn activate(game: &mut Game, card: CardId, slot: u16) {
    choose(game, |action| {
        matches!(
            action,
            Action::Activate { card: source, ability, .. }
                | Action::AnnounceActivate { card: source, ability, .. }
                if *source == card && *ability == slot
        )
    });
    if game.state.announcing.is_some() {
        pay(game);
    }
}

fn reach_attackers(game: &mut Game) {
    for _ in 0..12 {
        if game.state.pending == Pending::Attackers {
            return;
        }
        act(game, Action::Pass);
    }
    panic!("did not reach the attackers step");
}

#[test]
fn scale_blessing_uses_the_counter_result_of_its_bolster() {
    let mut game = scenario(P);
    let first = put(&mut game, P, "Llanowar Elves", Zone::Battlefield);
    let second = put(&mut game, P, "Llanowar Elves", Zone::Battlefield);
    let existing = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let other_kind = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let opposing = put(&mut game, Q, "Llanowar Elves", Zone::Battlefield);
    game.set_counters(existing, Counters::of(CounterKind::PlusOne, 1));
    game.set_counters(other_kind, Counters::of(CounterKind::Lore, 1));
    game.set_counters(opposing, Counters::of(CounterKind::PlusOne, 1));
    let blessing = put(&mut game, P, "Scale Blessing", Zone::Hand);
    cast(&mut game, blessing, None);
    passes(&mut game);
    let action = Action::ChooseEffectObject {
        object: game.object_ref(second),
    };
    let index = game
        .legal_actions()
        .iter()
        .position(|row| row == &action)
        .unwrap();
    let mut branch = scenario(P);
    branch.restore(&game.snapshot()).unwrap();
    act(&mut game, action);
    branch.apply_index(P, branch.revision(), index).unwrap();
    assert_eq!(game.snapshot(), branch.snapshot());
    assert_eq!(game.counter_count(first, CounterKind::PlusOne), 0);
    assert_eq!(game.counter_count(second, CounterKind::PlusOne), 2);
    assert_eq!(game.counter_count(existing, CounterKind::PlusOne), 2);
    assert_eq!(game.counter_count(other_kind, CounterKind::PlusOne), 0);
    assert_eq!(game.counter_count(opposing, CounterKind::PlusOne), 1);
}

#[test]
fn qarsi_can_fund_both_sandstorm_charger_turn_up_methods() {
    let mut game = scenario(P);
    let qarsi = put(&mut game, P, "Qarsi Deceiver", Zone::Battlefield);
    let charger = put(&mut game, P, "Sandstorm Charger", Zone::Library);
    let entry = game.manifest_entry(game.object_ref(charger), P).unwrap();
    game.stage_entries(vec![entry], None);
    assert!(!game.advance_entries());
    let object = game.object_ref(charger);
    assert_eq!(game.observe(Q).face_down_permanents[0].underlying, None);
    game.state.players[P.index()].mana = [1, 0, 0, 0, 0, 3];
    act(
        &mut game,
        Action::ActivateMana {
            card: qarsi,
            ability: 0,
            counter_payment: Counters::default(),
            payment: [0; 6],
            production: [0, 0, 0, 0, 0, 1],
        },
    );
    let cost = ManaCost::with_symbols(4, &[ChoiceColor::White]);
    let mut printed = game.clone();
    act(&mut printed, Action::BeginFaceUp { object, cost });
    act(&mut game, Action::BeginMorphFaceUp { object, cost });
    for branch in [&mut printed, &mut game] {
        choose(branch, |action| matches!(action, Action::PayFaceUp { .. }));
        assert_eq!(branch.object_ref(charger), object);
    }
    assert_eq!(stats(&printed, charger), (3, 4));
    assert_eq!(stats(&game, charger), (4, 5));
}

#[test]
fn shorecrasher_resolves_the_stat_choice_then_returns_face_down() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Shorecrasher Elemental", Zone::Battlefield);
    let before = game.object_ref(source);
    activate(&mut game, source, 1);
    assert_eq!(game.state.pending, Pending::Priority);
    passes(&mut game);
    let mut other = game.clone();
    act(&mut game, Action::ChooseOptional { accept: true });
    act(&mut other, Action::ChooseOptional { accept: false });
    assert_eq!(stats(&game, source), (4, 2));
    assert_eq!(stats(&other, source), (2, 4));
    activate(&mut game, source, 0);
    settle(&mut game);
    let returned = game.object_ref(source);
    assert_ne!(before, returned);
    assert_eq!(stats(&game, source), (2, 2));
    assert!(game.is_face_down(returned));
    assert_eq!(
        game.observe(Q).face_down_permanents[0].cause,
        FaceDownCause::OtherEffect
    );
    let cost = ManaCost::with_symbols(4, &[ChoiceColor::Blue]);
    reject(
        &mut game,
        Action::BeginFaceUp {
            object: returned,
            cost,
        },
    );
    act(
        &mut game,
        Action::BeginMorphFaceUp {
            object: returned,
            cost,
        },
    );
    choose(&mut game, |action| {
        matches!(action, Action::PayFaceUp { .. })
    });
    assert_eq!(stats(&game, source), (4, 4));
}

#[test]
fn exemplars_can_target_grant_keywords_or_return_its_exact_incarnation() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Ojutai Exemplars", Zone::Battlefield);
    let target = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut game, P, "Divination", Zone::Hand);
    cast(&mut game, spell, None);
    let original = game.object_ref(source);

    let mut tap = game.clone();
    act(&mut tap, Action::ChooseMode { mode: 0 });
    act(
        &mut tap,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    settle(&mut tap);
    assert!(tap.object_view(target).tapped);
    assert_eq!(tap.object_ref(source), original);

    let mut grant = game.clone();
    act(&mut grant, Action::ChooseMode { mode: 1 });
    settle(&mut grant);
    assert!(
        grant
            .keywords(source)
            .contains(Keywords::FIRST_STRIKE.union(Keywords::LIFELINK))
    );
    assert_eq!(grant.object_ref(source), original);

    act(&mut game, Action::ChooseMode { mode: 2 });
    settle(&mut game);
    let returned = game.object_view(source);
    assert!(returned.tapped);
    assert_eq!(returned.zone, Zone::Battlefield);
    assert_eq!(returned.controller, P);
    assert_eq!(returned.reference.generation, original.generation + 2);
}

#[test]
fn orator_uses_a_dragon_witness_from_cast_time() {
    for (controlled, reveal) in [(false, false), (true, false), (false, true)] {
        let mut game = scenario(P);
        let source = put(&mut game, P, "Orator of Ojutai", Zone::Hand);
        let hand = put(&mut game, P, "Shivan Dragon", Zone::Hand);
        let hand_ref = game.object_ref(hand);
        let witness = controlled.then(|| put(&mut game, P, "Shivan Dragon", Zone::Battlefield));
        act(&mut game, Action::AnnounceCast { card: source });
        act(&mut game, Action::ChooseCastBehold { pay: reveal });
        pay(&mut game);
        if reveal {
            choose(&mut game, |action| {
                matches!(action, Action::ChooseCastCost { .. })
            });
            act(&mut game, Action::ChooseBeholdCost { object: hand_ref });
        }
        assert_eq!(game.observe(Q).known_hand.contains(&hand_ref), reveal);
        if let Some(witness) = witness {
            game.move_object(witness, Zone::Graveyard);
        } else {
            put(&mut game, P, "Shivan Dragon", Zone::Battlefield);
        }
        settle(&mut game);
        assert_eq!(
            game.state.players[P.index()].cards_drawn_this_turn,
            if controlled || reveal { 1 } else { 0 }
        );
        assert!(
            game.keywords(source)
                .contains(Keywords::DEFENDER.union(Keywords::FLYING))
        );
    }
}

#[test]
fn illusory_gains_takes_a_hexproof_entrant_without_targeting() {
    let mut game = scenario(P);
    let old = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let aura = put(&mut game, P, "Illusory Gains", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(old)));
    settle(&mut game);
    assert_eq!(game.object_view(old).controller, P);
    game.state.active = Q;
    game.give_priority();
    let incoming = put(&mut game, Q, "Slippery Bogle", Zone::Hand);
    cast(&mut game, incoming, None);
    passes(&mut game);
    assert_eq!(game.state.stack.len(), 1);
    assert!(game.state.stack[0].targets.is_empty());
    settle(&mut game);
    assert_eq!(
        game.object_view(aura).attached_to,
        Some(game.object_ref(incoming))
    );
    assert_eq!(game.object_view(incoming).controller, P);
    assert_eq!(game.object_view(old).controller, Q);
}

#[test]
fn mirror_mockery_copies_an_attacker_and_cleans_up_at_end_of_combat() {
    let mut game = scenario(P);
    let bearer = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let aura = put(&mut game, P, "Mirror Mockery", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(bearer)));
    settle(&mut game);
    game.state.active = Q;
    game.give_priority();
    reach_attackers(&mut game);
    act(&mut game, Action::Attack { card: bearer });
    act(&mut game, Action::FinishAttackers);
    passes(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    let copies: Vec<_> = game
        .observe(P)
        .objects
        .into_iter()
        .filter(|object| {
            object.zone == Zone::Battlefield && object.controller == P && object.token.is_some()
        })
        .collect();
    assert_eq!(copies.len(), 1);
    assert_eq!(copies[0].card, game.object_view(bearer).card);
    assert!(!copies[0].tapped);
    let id = copies[0].id;
    passes(&mut game);
    act(&mut game, Action::FinishBlockers);
    for _ in 0..15 {
        if game.object_view(id).zone != Zone::Battlefield {
            break;
        }
        act(&mut game, Action::Pass);
    }
    assert_ne!(game.object_view(id).zone, Zone::Battlefield);
    assert_eq!(game.object_view(bearer).zone, Zone::Battlefield);
}

#[test]
fn myth_realized_gains_and_reads_live_lore_after_animating() {
    let mut game = scenario(P);
    let myth = put(&mut game, P, "Myth Realized", Zone::Battlefield);
    let spell = put(&mut game, P, "Divination", Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(game.counter_count(myth, CounterKind::Lore), 1);
    activate(&mut game, myth, 1);
    settle(&mut game);
    assert!(game.has_subtype(myth, "Monk"));
    assert!(game.has_subtype(myth, "Avatar"));
    assert_eq!(stats(&game, myth), (1, 1));
    activate(&mut game, myth, 0);
    settle(&mut game);
    assert_eq!(stats(&game, myth), (2, 2));
}

#[test]
fn living_lore_links_only_the_instant_or_sorcery_it_actually_exiles() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Living Lore", Zone::Hand);
    let chosen = put(&mut game, P, "Divination", Zone::Graveyard);
    let other = put(&mut game, P, "Thrill of Possibility", Zone::Graveyard);
    let land = put(&mut game, P, "Island", Zone::Graveyard);
    let foreign = put(&mut game, Q, "Divination", Zone::Graveyard);
    cast(&mut game, source, None);
    passes(&mut game);
    let object = game.object_ref(chosen);
    assert_eq!(
        game.observe(Q).entry_exile.unwrap().candidates,
        [object, game.object_ref(other)]
    );
    for card in [land, foreign] {
        let illegal = game.object_ref(card);
        reject(&mut game, Action::ChooseEntryExile { object: illegal });
    }
    act(&mut game, Action::ChooseEntryExile { object });
    assert_eq!(stats(&game, source), (3, 3));
    assert_eq!(
        game.observe(Q).linked_exile[0].exiled,
        game.object_ref(chosen)
    );
    assert_eq!(game.object_view(other).zone, Zone::Graveyard);
}

#[test]
fn secure_the_wastes_creates_x_white_warriors() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Secure the Wastes", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseX { value: 3 });
    pay(&mut game);
    settle(&mut game);
    let warriors: Vec<_> = game
        .observe(P)
        .objects
        .into_iter()
        .filter(|object| {
            object.zone == Zone::Battlefield && object.controller == P && object.token.is_some()
        })
        .collect();
    assert_eq!(warriors.len(), 3);
    for warrior in warriors {
        assert_eq!(warrior.colors, colors::WHITE);
        assert!(game.has_subtype(warrior.id, "Warrior"));
        assert_eq!(stats(&game, warrior.id), (1, 1));
        assert!(!warrior.tapped);
    }
}

fn cast_face_down(game: &mut Game, name: &str) -> ObjectRef {
    let card = put(game, P, name, Zone::Hand);
    act(game, Action::AnnounceMorph { card });
    pay(game);
    let public = game.observe(Q).face_down_spells[0].object.card;
    settle(game);
    game.object_ref(public)
}

fn turn_up(game: &mut Game, object: ObjectRef, generic: u32, colors: &[ChoiceColor]) {
    let cost = ManaCost::with_symbols(generic, colors);
    act(game, Action::BeginMorphFaceUp { object, cost });
    choose(game, |action| matches!(action, Action::PayFaceUp { .. }));
}

fn card_target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

#[test]
fn simple_megamorph_cards_reveal_their_individual_stats_and_keywords() {
    for (name, generic, color, expected, keywords) in [
        (
            "Gudul Lurker",
            0,
            ChoiceColor::Blue,
            (2, 2),
            Keywords::CANT_BE_BLOCKED,
        ),
        (
            "Misthoof Kirin",
            1,
            ChoiceColor::White,
            (3, 2),
            Keywords::FLYING.union(Keywords::VIGILANCE),
        ),
        (
            "Ojutai Interceptor",
            3,
            ChoiceColor::Blue,
            (4, 2),
            Keywords::FLYING,
        ),
    ] {
        let mut game = scenario(P);
        let source = cast_face_down(&mut game, name);
        assert_eq!(stats(&game, source.card), (2, 2), "{name}");
        assert_eq!(
            game.observe(Q).face_down_permanents[0].underlying,
            None,
            "{name}"
        );
        assert!(!game.keywords(source.card).contains(keywords), "{name}");
        turn_up(&mut game, source, generic, &[color]);
        assert_eq!(game.object_ref(source.card), source, "{name}");
        assert_eq!(
            game.counter_count(source.card, CounterKind::PlusOne),
            1,
            "{name}"
        );
        assert_eq!(stats(&game, source.card), expected, "{name}");
        assert!(game.keywords(source.card).contains(keywords), "{name}");
    }
}

#[test]
fn white_megamorph_triggers_use_live_enemy_power_and_other_controlled_dragons() {
    let mut game = scenario(P);
    let hidden = cast_face_down(&mut game, "Hidden Dragonslayer");
    let big = put(&mut game, Q, "Shivan Dragon", Zone::Battlefield);
    let small = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let own_dragon = put(&mut game, P, "Shivan Dragon", Zone::Battlefield);
    turn_up(&mut game, hidden, 2, &[ChoiceColor::White]);
    for illegal in [small, own_dragon] {
        reject(&mut game, card_target(illegal));
    }
    act(&mut game, card_target(big));
    settle(&mut game);
    assert_eq!(game.object_view(big).zone, Zone::Graveyard);
    assert!(game.keywords(hidden.card).contains(Keywords::LIFELINK));
    assert_eq!(stats(&game, hidden.card), (3, 2));

    let other_dragon = put(&mut game, Q, "Shivan Dragon", Zone::Battlefield);
    let shield = cast_face_down(&mut game, "Shieldhide Dragon");
    turn_up(
        &mut game,
        shield,
        5,
        &[ChoiceColor::White, ChoiceColor::White],
    );
    settle(&mut game);
    assert_eq!(game.counter_count(shield.card, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(own_dragon, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(other_dragon, CounterKind::PlusOne), 0);
    assert_eq!(game.counter_count(hidden.card, CounterKind::PlusOne), 1);
    assert!(
        game.keywords(shield.card)
            .contains(Keywords::FLYING.union(Keywords::LIFELINK))
    );
}

#[test]
fn monastery_loremaster_recovers_only_its_controllers_noncreature_nonland_card() {
    let mut game = scenario(P);
    let source = cast_face_down(&mut game, "Monastery Loremaster");
    let wanted = put(&mut game, P, "Divination", Zone::Graveyard);
    let land = put(&mut game, P, "Island", Zone::Graveyard);
    let creature = put(&mut game, P, "Bear Cub", Zone::Graveyard);
    let foreign = put(&mut game, Q, "Divination", Zone::Graveyard);
    turn_up(&mut game, source, 5, &[ChoiceColor::Blue]);
    for illegal in [land, creature, foreign] {
        reject(&mut game, card_target(illegal));
    }
    act(&mut game, card_target(wanted));
    settle(&mut game);
    assert_eq!(game.object_view(wanted).zone, Zone::Hand);
    assert_eq!(stats(&game, source.card), (4, 3));
}

#[test]
fn blue_megamorph_counters_distinguish_instant_sorcery_and_taxed_spells() {
    for (name, generic, can_pay) in [
        ("Stratus Dancer", 1, false),
        ("Silumgar Spell-Eater", 4, false),
        ("Silumgar Spell-Eater", 4, true),
    ] {
        let mut game = scenario(P);
        let source = cast_face_down(&mut game, name);
        game.state.active = Q;
        game.give_priority();
        let creature = put(&mut game, Q, "Bear Cub", Zone::Hand);
        cast(&mut game, creature, None);
        let bolt = put(&mut game, Q, "Shock", Zone::Hand);
        cast(&mut game, bolt, Some(Target::Player(P)));
        act(&mut game, Action::Pass);
        turn_up(&mut game, source, generic, &[ChoiceColor::Blue]);
        if name == "Stratus Dancer" {
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Spell(creature),
                },
            );
        }
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Spell(bolt),
            },
        );
        passes(&mut game);
        if name == "Silumgar Spell-Eater" {
            if can_pay {
                choose(
                    &mut game,
                    |action| matches!(action, Action::PayResolutionMana { payment } if payment.iter().sum::<u32>() == 3),
                );
            } else {
                act(&mut game, Action::DeclineResolutionMana);
            }
            assert_eq!(stats(&game, source.card), (3, 4));
        } else {
            assert!(game.keywords(source.card).contains(Keywords::FLYING));
        }
        settle(&mut game);
        assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
        assert_eq!(
            game.state.players[P.index()].life,
            STARTING_LIFE - if can_pay { 2 } else { 0 }
        );
    }
}

#[test]
fn dragon_hunter_blocks_a_flying_dragon_and_ignores_its_damage() {
    let mut game = scenario(P);
    let dragon = put(&mut game, P, "Shivan Dragon", Zone::Battlefield);
    let hawk = put(&mut game, P, "Healer's Hawk", Zone::Battlefield);
    let hunter = put(&mut game, Q, "Dragon Hunter", Zone::Battlefield);
    assert_eq!(stats(&game, hunter), (2, 1));
    reach_attackers(&mut game);
    for card in [dragon, hawk] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    passes(&mut game);
    reject(
        &mut game,
        Action::Block {
            blocker: hunter,
            attacker: hawk,
        },
    );
    act(
        &mut game,
        Action::Block {
            blocker: hunter,
            attacker: dragon,
        },
    );
    act(&mut game, Action::FinishBlockers);
    for _ in 0..12 {
        if game.state.step == Step::EndCombat {
            break;
        }
        act(&mut game, Action::Pass);
    }
    assert_eq!(game.state.step, Step::EndCombat);
    assert_eq!(game.object_view(hunter).damage, 0);
    assert_eq!(game.object_view(hunter).zone, Zone::Battlefield);
    assert_eq!(game.state.players[Q.index()].life, STARTING_LIFE - 1);
}

#[test]
fn bolster_creatures_and_repeatable_enchantment_use_their_printed_events() {
    for name in [
        "Dromoka Captain",
        "Sandcrafter Mage",
        "Echoes of the Kin Tree",
    ] {
        let mut game = scenario(P);
        let small = put(&mut game, P, "Llanowar Elves", Zone::Battlefield);
        let big = put(&mut game, P, "Hill Giant", Zone::Battlefield);
        let source = put(&mut game, P, name, Zone::Hand);
        cast(&mut game, source, None);
        settle(&mut game);
        assert_eq!(
            game.counter_count(small, CounterKind::PlusOne),
            u64::from(name == "Sandcrafter Mage"),
            "{name}"
        );
        match name {
            "Dromoka Captain" => {
                assert!(game.keywords(source).contains(Keywords::FIRST_STRIKE));
                // Entry's summoning sickness wears off before the attack.
                game.state.objects[source as usize].summoning_sick = false;
                reach_attackers(&mut game);
                act(&mut game, Action::Attack { card: source });
                act(&mut game, Action::FinishAttackers);
                passes(&mut game);
                let chosen = game.object_ref(small);
                act(&mut game, Action::ChooseEffectObject { object: chosen });
            }
            "Echoes of the Kin Tree" => {
                activate(&mut game, source, 0);
                settle(&mut game);
                activate(&mut game, source, 0);
                passes(&mut game);
            }
            _ => {}
        }
        assert_eq!(
            game.counter_count(small, CounterKind::PlusOne),
            if name == "Echoes of the Kin Tree" {
                2
            } else {
                1
            },
            "{name}"
        );
        assert_eq!(game.counter_count(big, CounterKind::PlusOne), 0, "{name}");
    }
}

#[test]
fn combat_removal_distinguishes_surge_colors_and_enduring_bolster() {
    for name in ["Enduring Victory", "Surge of Righteousness"] {
        let mut game = scenario(Q);
        let red = put(&mut game, Q, "Goblin Piker", Zone::Battlefield);
        let green = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
        let waiting = put(&mut game, Q, "Goblin Piker", Zone::Battlefield);
        let friendly = put(&mut game, P, "Llanowar Elves", Zone::Battlefield);
        let answer = put(&mut game, P, name, Zone::Hand);
        reach_attackers(&mut game);
        for card in [red, green] {
            act(&mut game, Action::Attack { card });
        }
        act(&mut game, Action::FinishAttackers);
        act(&mut game, Action::Pass);
        game.state.players[P.index()].mana = [1, 0, 0, 0, 0, 4];
        act(&mut game, Action::AnnounceCast { card: answer });
        reject(&mut game, card_target(waiting));
        if name == "Surge of Righteousness" {
            reject(&mut game, card_target(green));
        } else {
            assert!(game.legal_actions().contains(&card_target(green)));
        }
        act(&mut game, card_target(red));
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(red).zone, Zone::Graveyard, "{name}");
        assert_eq!(
            game.counter_count(friendly, CounterKind::PlusOne),
            u64::from(name == "Enduring Victory"),
            "{name}"
        );
        assert_eq!(
            game.state.players[P.index()].life,
            STARTING_LIFE
                + if name == "Surge of Righteousness" {
                    2
                } else {
                    0
                },
            "{name}"
        );
    }
}

#[test]
fn gleam_and_graceblade_distinguish_bearer_auras_and_other_controlled_counters() {
    let mut game = scenario(P);
    let artisan = put(&mut game, P, "Graceblade Artisan", Zone::Battlefield);
    let upkeep = put(&mut game, P, "Llanowar Elves", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    game.set_counters(artisan, Counters::of(CounterKind::PlusOne, 1));
    game.set_counters(upkeep, Counters::of(CounterKind::PlusOne, 2));
    game.set_counters(enemy, Counters::of(CounterKind::PlusOne, 4));
    let gleam = put(&mut game, P, "Gleam of Authority", Zone::Hand);
    cast(&mut game, gleam, Some(Target::Card(artisan)));
    settle(&mut game);
    assert_eq!(stats(&game, artisan), (7, 8));
    assert!(game.keywords(artisan).contains(Keywords::VIGILANCE));
    let grantor = game.object_ref(gleam);
    act(
        &mut game,
        Action::AnnounceAttachedAbility {
            grantor,
            ability: 0,
        },
    );
    act(
        &mut game,
        Action::PayCosts {
            payment: [1, 0, 0, 0, 0, 0],
        },
    );
    settle(&mut game);
    assert!(game.object_view(artisan).tapped);
    assert!(!game.object_view(gleam).tapped);
    assert_eq!(game.counter_count(upkeep, CounterKind::PlusOne), 3);
    assert_eq!(stats(&game, artisan), (8, 9));
    game.move_object(gleam, Zone::Graveyard);
    assert_eq!(stats(&game, artisan), (3, 4));
}

#[test]
fn radiant_purge_exiles_only_multicolored_creatures_or_enchantments() {
    let mut game = scenario(P);
    let creature = put(&mut game, Q, "Shivan Dragon", Zone::Battlefield);
    let colorless = put(&mut game, Q, "Ornithopter", Zone::Battlefield);
    let multicolored = put(&mut game, Q, "Slippery Bogle", Zone::Battlefield);
    let legal = put(&mut game, Q, "Good-Fortune Unicorn", Zone::Battlefield);
    let enchantment = put(&mut game, Q, "Warleader's Call", Zone::Battlefield);
    let spell = put(&mut game, P, "Radiant Purge", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    for card in [creature, colorless, multicolored] {
        reject(&mut game, card_target(card));
    }
    let mut enchantment_branch = game.clone();
    for (branch, target) in [(&mut game, legal), (&mut enchantment_branch, enchantment)] {
        act(branch, card_target(target));
        pay(branch);
        settle(branch);
        assert_eq!(branch.object_view(target).zone, Zone::Exile);
    }
}

#[test]
fn silkwrap_returns_its_small_opposing_creature_under_its_owners_control() {
    let mut game = scenario(P);
    let small = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    game.record_control(game.object_ref(small), Q, None);
    let big = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let friendly = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let aura = put(&mut game, P, "Silkwrap", Zone::Hand);
    cast(&mut game, aura, None);
    passes(&mut game);
    for card in [big, friendly] {
        reject(&mut game, card_target(card));
    }
    act(&mut game, card_target(small));
    settle(&mut game);
    assert_eq!(game.object_view(small).zone, Zone::Exile);
    let removal = put(&mut game, P, "Naturalize", Zone::Hand);
    cast(&mut game, removal, Some(Target::Card(aura)));
    settle(&mut game);
    assert_eq!(game.object_view(small).zone, Zone::Battlefield);
    assert_eq!(game.object_view(small).controller, P);
}

#[test]
fn great_teachers_decree_and_void_squall_resolve_their_effects_and_rebound() {
    let mut game = scenario(P);
    let friendly = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let permanent = put(&mut game, Q, "Short Sword", Zone::Battlefield);
    let land = put(&mut game, Q, "Island", Zone::Battlefield);
    let decree = put(&mut game, P, "Great Teacher's Decree", Zone::Hand);
    cast(&mut game, decree, None);
    settle(&mut game);
    assert_eq!(stats(&game, friendly), (4, 3));
    assert_eq!(stats(&game, enemy), (3, 3));
    assert_eq!(game.object_view(decree).zone, Zone::Exile);
    let squall = put(&mut game, P, "Void Squall", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: squall });
    reject(&mut game, card_target(land));
    act(&mut game, card_target(permanent));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(permanent).zone, Zone::Hand);
    assert_eq!(game.object_view(squall).zone, Zone::Exile);
}

#[test]
fn profound_journey_returns_an_aura_without_casting_it() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Profound Journey", Zone::Hand);
    let aura = put(&mut game, P, "Pacifism", Zone::Graveyard);
    let invalid = put(&mut game, P, "Divination", Zone::Graveyard);
    let foreign = put(&mut game, Q, "Pacifism", Zone::Graveyard);
    // Noncast attachment can choose a creature with opposing hexproof.
    let creature = put(&mut game, Q, "Slippery Bogle", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: source });
    for card in [invalid, foreign] {
        reject(&mut game, card_target(card));
    }
    act(&mut game, card_target(aura));
    pay(&mut game);
    passes(&mut game);
    let bearer = game.object_ref(creature);
    let attach = Action::ChooseAuraAttachment { object: bearer };
    if game.legal_actions().contains(&attach) {
        act(&mut game, attach);
    }
    settle(&mut game);
    assert_eq!(game.object_view(aura).zone, Zone::Battlefield);
    assert_eq!(game.object_view(aura).attached_to, Some(bearer));
    assert_eq!(game.object_view(source).zone, Zone::Exile);
}

#[test]
fn sight_beyond_sight_privately_selects_one_of_two_and_rebounds() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Sight Beyond Sight", Zone::Hand);
    let lower = put(&mut game, P, "Divination", Zone::Library);
    let selected = put(&mut game, P, "Island", Zone::Library);
    let top = put(&mut game, P, "Mountain", Zone::Library);
    cast(&mut game, spell, None);
    passes(&mut game);
    assert!(game.observe(Q).library_selection.is_none());
    let view = game.observe(P).library_selection.unwrap();
    assert_eq!(
        view.remaining
            .iter()
            .map(|object| object.id)
            .collect::<Vec<_>>(),
        [top, selected]
    );
    reject(&mut game, Action::SelectLibrary { card: lower });
    act(&mut game, Action::SelectLibrary { card: selected });
    let finish = Action::FinishLibrarySelection;
    if game.legal_actions().contains(&finish) {
        act(&mut game, finish);
    }
    let order = Action::OrderLibraryBottom { card: top };
    if game.legal_actions().contains(&order) {
        act(&mut game, order);
    }
    settle(&mut game);
    assert_eq!(game.object_view(selected).zone, Zone::Hand);
    assert_eq!(game.state.players[P.index()].library.first(), Some(&top));
    assert_eq!(game.object_view(spell).zone, Zone::Exile);
}

#[test]
fn strongarm_sunscorch_and_youthful_scholar_trigger_on_their_distinct_events() {
    let mut game = scenario(P);
    let strongarm = put(&mut game, P, "Strongarm Monk", Zone::Battlefield);
    let scholar = put(&mut game, P, "Youthful Scholar", Zone::Battlefield);
    let regent = put(&mut game, Q, "Sunscorch Regent", Zone::Battlefield);
    let ally = put(&mut game, P, "Bear Cub", Zone::Hand);
    cast(&mut game, ally, None);
    settle(&mut game);
    assert_eq!(stats(&game, strongarm), (3, 3));
    assert_eq!(game.counter_count(regent, CounterKind::PlusOne), 1);
    assert_eq!(game.state.players[Q.index()].life, STARTING_LIFE + 1);

    let spell = put(&mut game, P, "Divination", Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(stats(&game, strongarm), (4, 4));
    assert_eq!(stats(&game, scholar), (3, 3));
    assert_eq!(stats(&game, ally), (3, 3));
    assert_eq!(stats(&game, regent), (6, 5));
    assert!(game.keywords(regent).contains(Keywords::FLYING));
    assert_eq!(game.state.players[Q.index()].life, STARTING_LIFE + 2);

    let removal = put(&mut game, Q, "Murder", Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, removal, Some(Target::Card(scholar)));
    settle(&mut game);
    assert_eq!(game.object_view(scholar).zone, Zone::Graveyard);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 4);
    assert_eq!(game.counter_count(regent, CounterKind::PlusOne), 2);
}

#[test]
fn encase_in_ice_flashes_in_and_checks_the_aura_and_untap_restriction() {
    let mut game = scenario(Q);
    let source = put(&mut game, P, "Encase in Ice", Zone::Hand);
    let red = put(&mut game, Q, "Goblin Piker", Zone::Battlefield);
    let blue = put(&mut game, Q, "Air Elemental", Zone::Battlefield);
    act(&mut game, Action::Pass);
    act(&mut game, Action::AnnounceCast { card: source });
    reject(&mut game, card_target(blue));
    act(&mut game, card_target(red));
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(red).tapped);
    assert_eq!(
        game.object_view(source).attached_to,
        Some(game.object_ref(red))
    );
    game.begin_step(Step::Untap);
    assert!(!game.untap_active_player());
    assert!(game.object_view(red).tapped);
    game.move_object(source, Zone::Graveyard);
    assert!(!game.untap_active_player());
    assert!(!game.object_view(red).tapped);
}

#[test]
fn icefall_regent_taxes_only_opposing_spells_and_links_the_untap_to_control() {
    let mut game = scenario(P);
    let regent = put(&mut game, P, "Icefall Regent", Zone::Hand);
    let opposing = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let friendly = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    cast(&mut game, regent, None);
    passes(&mut game);
    reject(&mut game, card_target(friendly));
    act(&mut game, card_target(opposing));
    settle(&mut game);
    assert!(game.keywords(regent).contains(Keywords::FLYING));
    assert!(game.object_view(opposing).tapped);
    act(&mut game, Action::Pass);
    let bolt = put(&mut game, Q, "Shock", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: bolt });
    act(&mut game, card_target(regent));
    assert_eq!(game.mana_payment_domain().unwrap().generic, 2);
    pay(&mut game);
    settle(&mut game);
    game.state.active = Q;
    game.begin_step(Step::Untap);
    assert!(!game.untap_active_player());
    assert!(game.object_view(opposing).tapped);
    game.record_control(game.object_ref(regent), Q, None);
    assert!(!game.untap_active_player());
    assert!(!game.object_view(opposing).tapped);
}

#[test]
fn learn_from_the_past_shuffles_the_targeted_graveyard_but_its_caster_draws() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Learn from the Past", Zone::Hand);
    let draw = put(&mut game, P, "Island", Zone::Library);
    let own = put(&mut game, P, "Divination", Zone::Graveyard);
    let opposing = put(&mut game, Q, "Opt", Zone::Graveyard);
    let opposing_permanent = put(&mut game, Q, "Bear Cub", Zone::Graveyard);
    cast(&mut game, spell, Some(Target::Player(Q)));
    settle(&mut game);
    for card in [opposing, opposing_permanent] {
        assert_eq!(game.object_view(card).zone, Zone::Library);
        assert!(game.state.players[Q.index()].library.contains(&card));
    }
    assert_eq!(game.object_view(own).zone, Zone::Graveyard);
    assert_eq!(game.object_view(draw).zone, Zone::Hand);
    assert_eq!(game.state.players[Q.index()].cards_drawn_this_turn, 0);
}

#[test]
fn profaner_bounces_strictly_smaller_opposing_creatures_using_the_exploited_toughness() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Profaner of the Dead", Zone::Hand);
    let fodder = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let small = put(&mut game, Q, "Slippery Bogle", Zone::Battlefield);
    let equal = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let friendly = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    cast(&mut game, spell, None);
    passes(&mut game);
    passes(&mut game);
    let sacrificed = game.object_ref(fodder);
    act(&mut game, Action::Sacrifice { object: sacrificed });
    settle(&mut game);
    assert_eq!(game.object_view(fodder).zone, Zone::Graveyard);
    assert_eq!(game.object_view(small).zone, Zone::Hand);
    for card in [equal, friendly, spell] {
        assert_eq!(game.object_view(card).zone, Zone::Battlefield);
    }
}

#[test]
fn silumgar_sorcerer_flashes_in_and_exploits_to_counter_a_creature_spell() {
    let mut game = scenario(Q);
    let sorcerer = put(&mut game, P, "Silumgar Sorcerer", Zone::Hand);
    let fodder = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let creature = put(&mut game, Q, "Bear Cub", Zone::Hand);
    let spell = put(&mut game, Q, "Shock", Zone::Hand);
    cast(&mut game, creature, None);
    cast(&mut game, spell, Some(Target::Player(P)));
    act(&mut game, Action::Pass);
    cast(&mut game, sorcerer, None);
    passes(&mut game);
    passes(&mut game);
    let sacrificed = game.object_ref(fodder);
    act(&mut game, Action::Sacrifice { object: sacrificed });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Spell(spell),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Spell(creature),
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(game.state.players[P.index()].life, STARTING_LIFE - 2);
    assert_eq!(stats(&game, sorcerer), (2, 1));
    assert!(game.keywords(sorcerer).contains(Keywords::FLYING));
}

#[test]
fn dragonlords_prerogative_and_silumgars_scorn_read_the_cast_witness() {
    for qualified in [false, true] {
        let mut game = scenario(P);
        let prerogative = put(&mut game, P, "Dragonlord's Prerogative", Zone::Hand);
        if qualified {
            put(&mut game, P, "Shivan Dragon", Zone::Battlefield);
        }
        act(&mut game, Action::AnnounceCast { card: prerogative });
        act(&mut game, Action::ChooseCastBehold { pay: false });
        pay(&mut game);
        act(&mut game, Action::Pass);
        let counter = put(&mut game, Q, "Counterspell", Zone::Hand);
        cast(&mut game, counter, Some(Target::Spell(prerogative)));
        settle(&mut game);
        assert_eq!(
            game.state.players[P.index()].cards_drawn_this_turn,
            if qualified { 4 } else { 0 }
        );

        let mut game = scenario(Q);
        let bolt = put(&mut game, Q, "Shock", Zone::Hand);
        let scorn = put(&mut game, P, "Silumgar's Scorn", Zone::Hand);
        let witness = put(&mut game, P, "Shivan Dragon", Zone::Hand);
        cast(&mut game, bolt, Some(Target::Player(P)));
        act(&mut game, Action::Pass);
        act(&mut game, Action::AnnounceCast { card: scorn });
        act(&mut game, Action::ChooseCastBehold { pay: qualified });
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Spell(bolt),
            },
        );
        pay(&mut game);
        if qualified {
            choose(&mut game, |action| {
                matches!(action, Action::ChooseCastCost { .. })
            });
            let object = game.object_ref(witness);
            act(&mut game, Action::ChooseBeholdCost { object });
        }
        passes(&mut game);
        if !qualified {
            choose(
                &mut game,
                |action| matches!(action, Action::PayResolutionMana { payment } if payment.iter().sum::<u32>() == 1),
            );
        }
        settle(&mut game);
        assert_eq!(
            game.state.players[P.index()].life,
            STARTING_LIFE - if qualified { 0 } else { 2 }
        );
    }
}

#[test]
fn skywise_teachings_creates_a_flying_blue_djinn_monk_only_if_paid() {
    let mut game = scenario(P);
    let teachings = put(&mut game, P, "Skywise Teachings", Zone::Battlefield);
    let creature = put(&mut game, P, "Bear Cub", Zone::Hand);
    cast(&mut game, creature, None);
    settle(&mut game);
    assert_eq!(game.controlled_token_ids(P).count(), 0);

    let spell = put(&mut game, P, "Divination", Zone::Hand);
    cast(&mut game, spell, None);
    passes(&mut game);
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineResolutionMana);
    settle(&mut declined);
    assert_eq!(declined.controlled_token_ids(P).count(), 0);
    act(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 1, 0, 0, 0, 1],
        },
    );
    settle(&mut game);
    let tokens: Vec<_> = game.controlled_token_ids(P).collect();
    assert_eq!(tokens.len(), 1);
    let token = game.object_view(tokens[0]);
    assert!(token.keywords.contains(Keywords::FLYING));
    assert!(token.has_subtype("Djinn") && token.has_subtype("Monk"));
    assert_eq!(token.colors, colors::BLUE);
    assert_eq!(stats(&game, token.id), (2, 2));
    assert_eq!(game.object_view(teachings).zone, Zone::Battlefield);
}
