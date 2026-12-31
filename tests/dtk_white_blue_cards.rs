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
