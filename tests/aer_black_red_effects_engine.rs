//! Aether Revolt effects using exact zone receipts and resolution choices.
use crate::support::*;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

const ARTIFACT_RETURN: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            kinds: 16,
            subject: DepartureSubject::OwnedBySourceController,
            nontoken: true,
            destinations: &[Zone::Graveyard],
            ..DepartureRule::ANY
        }),
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: true,
        })),
        program: &[
            Instruction::MayForPlayer {
                player: PlayerSet::Targeted,
                skip: 2,
            },
            Instruction::damage(3),
            Instruction::Skip(1),
            Instruction::ReturnEventCardToHand,
        ],
    }],
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn cast_artifact_sweep(game: &mut Game, sweep: CardId) {
    act(game, Action::AnnounceCast { card: sweep });
    act(game, Action::ChooseMode { mode: 1 });
    pay(game);
    pass_pair(game);
}

#[test]
fn artifact_return_uses_actual_graveyard_owner_and_the_opponents_damage_option() {
    let provider = Card::from_name("Glorious Anthem").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &ARTIFACT_RETURN)]);
    let mut game = scenario(P);
    let source = spawn(&mut game, P, provider, Zone::Battlefield);
    let own = put(&mut game, P, "Gingerbrute", Zone::Battlefield);
    let foreign = put(&mut game, Q, "Gingerbrute", Zone::Battlefield);
    let decoy = put(&mut game, P, "Gingerbrute", Zone::Graveyard);
    let token = spawn(
        &mut game,
        P,
        Card::from_catalogue_id(5487),
        Zone::Battlefield,
    );
    let switch = put(&mut game, P, "Switcheroo", Zone::Hand);
    let sweep = put(&mut game, P, "Cleansing Nova", Zone::Hand);
    let prevent = put(&mut game, Q, "Safe Passage", Zone::Hand);
    let exile = put(&mut game, Q, "Scarab Feast", Zone::Hand);

    announce(
        &mut game,
        switch,
        &[Target::Card(own), Target::Card(foreign)],
    );
    settle(&mut game);
    assert_eq!(game.object_view(own).controller, Q);
    assert_eq!(game.object_view(foreign).controller, P);
    cast_artifact_sweep(&mut game, sweep);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    assert!(!game.on_battlefield(token));
    let invalid = Action::ChooseTarget {
        target: Target::Player(P),
    };
    reject(&mut game, invalid);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    assert_eq!(
        game.state.stack.len(),
        1,
        "only the actual owner's nontoken artifact triggers"
    );

    let mut deny = game.clone();
    act(&mut deny, Action::Pass);
    cast(&mut deny, prevent, None);
    pass_pair(&mut deny);
    pass_pair(&mut deny);
    assert_eq!(deny.actor(), Some(Q));
    act(&mut deny, Action::ChooseOptional { accept: true });
    assert_eq!(deny.state.players[Q.index()].life, 20);
    assert_eq!(deny.object_view(own).zone, Zone::Graveyard);

    let mut stale = game.clone();
    act(&mut stale, Action::Pass);
    cast(&mut stale, exile, Some(Target::Card(own)));
    pass_pair(&mut stale);
    assert_eq!(stale.object_view(own).zone, Zone::Exile);
    pass_pair(&mut stale);
    act(&mut stale, Action::ChooseOptional { accept: false });
    assert_eq!(stale.object_view(own).zone, Zone::Exile);
    assert_eq!(stale.object_view(decoy).zone, Zone::Graveyard);

    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(Q));
    let mut accept = game.clone();
    act(&mut accept, Action::ChooseOptional { accept: true });
    assert_eq!(accept.state.players[Q.index()].life, 17);
    assert_eq!(accept.object_view(own).zone, Zone::Graveyard);
    let action = Action::ChooseOptional { accept: false };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &action)
        .unwrap();
    let mut indexed = game.clone();
    act(&mut game, action);
    indexed.apply_index(Q, indexed.revision(), index).unwrap();
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.state.players[Q.index()].life, 20);
    assert_eq!(game.object_view(own).zone, Zone::Hand);
    assert_eq!(game.object_view(decoy).zone, Zone::Graveyard);
    assert_eq!(game.object_view(foreign).zone, Zone::Graveyard);
}

#[test]
fn artifact_return_does_not_trigger_from_a_replaced_graveyard_destination() {
    let provider = Card::from_name("Glorious Anthem").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &ARTIFACT_RETURN)]);
    let mut game = scenario(P);
    spawn(&mut game, P, provider, Zone::Battlefield);
    put(&mut game, Q, "Rest in Peace", Zone::Battlefield);
    let artifact = put(&mut game, P, "Short Bow", Zone::Battlefield);
    let destroy = put(&mut game, P, "Disenchant", Zone::Hand);
    cast(&mut game, destroy, Some(Target::Card(artifact)));
    pass_pair(&mut game);
    assert_eq!(game.object_view(artifact).zone, Zone::Exile);
    assert_eq!(game.state.pending, Pending::Priority);
    assert!(game.state.stack.is_empty());
}

const SALVAGE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 0,
            relation: 0,
            other: false,
            nonland: true,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        &[Instruction::ExileGraveTargetAndSearchOwnLibraryForSameName],
    ),
    ..CardRules::EMPTY
};

#[test]
fn salvage_reveals_and_returns_any_number_of_matches_from_its_own_library() {
    let spell = Card::from_name("Divination").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &SALVAGE)]);
    let mut game = scenario(P);
    let source = spawn(&mut game, P, spell, Zone::Hand);
    let target = put(&mut game, P, "Gingerbrute", Zone::Graveyard);
    let hand = put(&mut game, P, "Gingerbrute", Zone::Hand);
    let grave = put(&mut game, P, "Gingerbrute", Zone::Graveyard);
    let foreign = put(&mut game, Q, "Gingerbrute", Zone::Library);
    let other_name = put(&mut game, P, "Opt", Zone::Library);
    let extras = [(); 6].map(|_| put(&mut game, P, "Gingerbrute", Zone::Library));
    let (found, unused) = extras.split_at(5);
    let rng = game.state.rng;
    let library = game.state.players[P.index()].library.clone();

    cast(&mut game, source, Some(Target::Card(target)));
    pass_pair(&mut game);
    assert_eq!(game.object_view(target).zone, Zone::Exile);
    assert_eq!(game.state.pending, Pending::EffectSearch { player: P });
    let search = game.observe(P).search_choice.unwrap();
    assert!(search.reveal);
    assert_eq!(search.minimum, 0);
    assert_eq!(search.destination, SearchDestination::Hand);
    assert!(game.observe(Q).search_choice.is_none());
    for card in [hand, grave, foreign, other_name] {
        reject(&mut game, Action::ChooseSearch { card });
    }

    let mut fail_to_find = game.clone();
    act(&mut fail_to_find, Action::FinishSearch);
    let mut shuffled = library.to_vec();
    let mut expected_rng = rng;
    expected_rng.shuffle(&mut shuffled);
    assert_eq!(&fail_to_find.state.players[P.index()].library[..], shuffled);
    assert_eq!(fail_to_find.state.rng, expected_rng);
    assert!(fail_to_find.observe(Q).zone_reveals.is_empty());

    for &card in found {
        act(&mut game, Action::ChooseSearch { card });
        assert_eq!(game.object_view(card).zone, Zone::Library);
    }
    assert!(game.observe(Q).zone_reveals.is_empty());
    let checkpoint = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == Action::FinishSearch)
        .unwrap();
    let mut indexed = game.clone();
    act(&mut game, Action::FinishSearch);
    indexed.apply_index(P, indexed.revision(), index).unwrap();
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&checkpoint).unwrap();
    assert_eq!(indexed.snapshot(), checkpoint);
    let revealed = game.observe(Q);
    let expected = Card::from_name("Gingerbrute").unwrap();
    assert_eq!(
        revealed
            .zone_reveals
            .iter()
            .filter(|reveal| {
                reveal.card == expected && reveal.owner == P && reveal.from == Zone::Library
            })
            .count(),
        found.len()
    );
    for &card in found {
        assert_eq!(game.object_view(card).zone, Zone::Hand);
        assert!(revealed.known_hand.contains(&game.object_ref(card)));
    }
    assert!(!revealed.known_hand.contains(&game.object_ref(hand)));
    assert_eq!(game.object_view(unused[0]).zone, Zone::Library);
    assert_eq!(game.object_view(grave).zone, Zone::Graveyard);
    assert_eq!(game.object_view(foreign).zone, Zone::Library);
    let mut remaining: Vec<_> = library
        .iter()
        .copied()
        .filter(|id| !found.contains(id))
        .collect();
    let mut expected_rng = rng;
    expected_rng.shuffle(&mut remaining);
    assert_eq!(&game.state.players[P.index()].library[..], remaining);
    assert_eq!(game.state.rng, expected_rng);
}

#[test]
fn salvage_reuses_search_restrictions_and_fizzles_if_its_target_incarnation_leaves() {
    let spell = Card::from_name("Divination").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &SALVAGE)]);
    let mut game = scenario(P);
    put(&mut game, Q, "Aven Mindcensor", Zone::Battlefield);
    let source = spawn(&mut game, P, spell, Zone::Hand);
    let target = put(&mut game, P, "Commit // Memory", Zone::Graveyard);
    let fifth = put(&mut game, P, "Commit // Memory", Zone::Library);
    for name in ["Plains", "Mountain", "Island"] {
        put(&mut game, P, name, Zone::Library);
    }
    let inside = put(&mut game, P, "Commit // Memory", Zone::Library);
    let answer = put(&mut game, Q, "Scarab Feast", Zone::Hand);
    let rng = game.state.rng;
    cast(&mut game, source, Some(Target::Card(target)));

    let mut stale = game.clone();
    act(&mut stale, Action::Pass);
    cast(&mut stale, answer, Some(Target::Card(target)));
    pass_pair(&mut stale);
    pass_pair(&mut stale);
    assert_eq!(stale.object_view(target).zone, Zone::Exile);
    assert_eq!(stale.state.pending, Pending::Priority);
    assert_eq!(stale.state.rng, rng);
    assert!(stale.observe(P).search_choice.is_none());

    let mut prohibited = game.clone();
    let ashiok = put(
        &mut prohibited,
        Q,
        "Ashiok, Dream Render",
        Zone::Battlefield,
    );
    prohibited.add_counter(ashiok, CounterKind::Loyalty, 5);
    let mut expected_library = prohibited.state.players[P.index()].library.to_vec();
    let mut expected_rng = rng;
    expected_rng.shuffle(&mut expected_library);
    pass_pair(&mut prohibited);
    assert_eq!(prohibited.object_view(target).zone, Zone::Exile);
    assert_eq!(prohibited.state.pending, Pending::Priority);
    assert_eq!(
        &prohibited.state.players[P.index()].library[..],
        expected_library
    );
    assert_eq!(prohibited.state.rng, expected_rng);
    assert!(prohibited.observe(Q).zone_reveals.is_empty());

    pass_pair(&mut game);
    assert_eq!(game.state.pending, Pending::EffectSearch { player: P });
    let search = game.observe(P).search_choice.unwrap();
    assert_eq!(search.cards.len(), 4);
    reject(&mut game, Action::ChooseSearch { card: fifth });
    act(&mut game, Action::ChooseSearch { card: inside });
    act(&mut game, Action::FinishSearch);
    assert_eq!(game.object_view(inside).zone, Zone::Hand);
    assert_eq!(game.object_view(fifth).zone, Zone::Library);
    assert_ne!(game.state.rng, rng);
}

fn resolve_tap_loot(game: &mut Game, racer: CardId) {
    for _ in 0..8 {
        if game.state.pending == Pending::Attackers {
            break;
        }
        act(game, Action::Pass);
    }
    assert_eq!(game.state.pending, Pending::Attackers);
    act(game, Action::Attack { card: racer });
    act(game, Action::FinishAttackers);
    assert!(game.object_view(racer).tapped);
    assert_eq!(game.state.stack.len(), 1);
    pass_pair(game);
}

#[test]
fn optional_single_discard_finishes_without_a_choice_when_hand_is_empty() {
    let mut game = scenario(P);
    let racer = put(&mut game, P, "Hangar Scrounger", Zone::Battlefield);
    let foreign = put(&mut game, Q, "Island", Zone::Hand);

    resolve_tap_loot(&mut game, racer);
    assert_eq!(game.state.pending, Pending::Priority);
    assert!(game.state.stack.is_empty());
    assert!(game.observe(P).effect_choice.is_none());
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 0);
    assert_eq!(game.object_view(foreign).zone, Zone::Hand);
}

#[test]
fn optional_single_discard_still_offers_a_private_choice_and_draws_after_payment() {
    let mut game = scenario(P);
    let racer = put(&mut game, P, "Hangar Scrounger", Zone::Battlefield);
    let discard = put(&mut game, P, "Island", Zone::Hand);
    let top = put(&mut game, P, "Opt", Zone::Library);
    resolve_tap_loot(&mut game, racer);

    let view = game.observe(P).effect_choice.unwrap();
    assert!(view.optional);
    assert_eq!(view.candidates, [game.object_ref(discard)]);
    assert!(game.observe(Q).effect_choice.is_none());
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineEffectPayment);
    assert_eq!(decline.object_view(discard).zone, Zone::Hand);
    assert_eq!(decline.object_view(top).zone, Zone::Library);
    act(&mut game, Action::Discard { card: discard });
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
}

const TRAWLER: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            kinds: 16,
            relation: CastRelation::You,
            subject: DepartureSubject::SelfOrOtherMatching,
            destinations: &[Zone::Graveyard],
            ..DepartureRule::ANY
        }),
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 16,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            predicate: &TargetPredicate::ManaValueLessThanEvent { other: false },
        })),
        program: &[Instruction::ReturnToHand],
    }],
    ..CardRules::EMPTY
};

fn graveyard_target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn announced_departure(game: &Game) -> &EventObjectView {
    game.state
        .announcing
        .as_ref()
        .unwrap()
        .item
        .event_object
        .as_ref()
        .unwrap()
}

#[test]
fn trawler_uses_each_simultaneous_departures_last_type_control_and_mana_value() {
    let provider = Card::from_name("Filigree Familiar").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &TRAWLER)]);
    let mut game = scenario(P);
    let source = spawn(&mut game, P, provider, Zone::Battlefield);
    let give_away = put(&mut game, P, "Steel Overseer", Zone::Battlefield);
    let take = put(&mut game, Q, "Gingerbrute", Zone::Battlefield);
    let replace = put(&mut game, P, "Iron Apprentice", Zone::Battlefield);
    let switch = put(&mut game, P, "Switcheroo", Zone::Hand);
    let aura = put(&mut game, P, "One with the Stars", Zone::Hand);
    let sweep = put(&mut game, P, "Cleansing Nova", Zone::Hand);
    let answer = put(&mut game, Q, "Scarab Feast", Zone::Hand);
    let equal = put(&mut game, P, "Solemn Simulacrum", Zone::Graveyard);
    let different_kind = put(&mut game, P, "Opt", Zone::Graveyard);
    let foreign = put(&mut game, Q, "Gingerbrute", Zone::Graveyard);
    let same_name = spawn(&mut game, P, provider, Zone::Graveyard);
    for _ in 0..3 {
        put(&mut game, P, "Plains", Zone::Battlefield);
    }
    game.add_counter(replace, CounterKind::Finality, 1);

    announce(
        &mut game,
        switch,
        &[Target::Card(give_away), Target::Card(take)],
    );
    settle(&mut game);
    assert_eq!(game.object_view(give_away).controller, Q);
    assert_eq!(game.object_view(take).controller, P);
    cast(&mut game, aura, Some(Target::Card(source)));
    settle(&mut game);
    assert_eq!(
        game.object_view(source).kinds,
        32,
        "the source retains its trigger as an enchantment"
    );
    let source_ref = game.object_ref(source);
    let take_ref = game.object_ref(take);
    game.apply_temporary_copy(
        take_ref,
        CopyRecipe::new(Card::from_name("Traxos, Scourge of Kroog").unwrap()),
        CopyDeadline::EndOfTurn,
    );
    cast_artifact_sweep(&mut game, sweep);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    assert_eq!(game.object_view(replace).zone, Zone::Exile);
    assert_eq!(game.object_view(take).zone, Zone::Graveyard);
    assert_eq!(game.object_view(give_away).zone, Zone::Graveyard);
    assert_eq!(game.state.ordering_triggers.len(), 2);
    let first = game
        .state
        .ordering_triggers
        .iter()
        .find(|item| {
            item.event_object
                .as_ref()
                .is_some_and(|event| event.object == take_ref)
        })
        .unwrap()
        .id;
    act(&mut game, Action::PutTrigger { id: first });
    assert_eq!(
        announced_departure(&game).facts,
        EventObjectFacts::DepartureManaValue(4)
    );
    for illegal in [take, equal, different_kind, foreign] {
        reject(&mut game, graveyard_target(illegal));
    }
    act(&mut game, graveyard_target(source));

    assert_eq!(announced_departure(&game).object, source_ref);
    assert_eq!(
        announced_departure(&game).facts,
        EventObjectFacts::DepartureManaValue(3)
    );
    reject(&mut game, graveyard_target(source));
    reject(&mut game, graveyard_target(same_name));
    act(&mut game, graveyard_target(give_away));

    let mut intervened = game.clone();
    act(&mut intervened, Action::Pass);
    cast(&mut intervened, answer, Some(Target::Card(give_away)));
    settle(&mut intervened);
    assert_eq!(intervened.object_view(give_away).zone, Zone::Exile);
    assert_eq!(intervened.object_view(source).zone, Zone::Hand);
    assert_eq!(intervened.object_view(same_name).zone, Zone::Graveyard);

    settle(&mut game);
    assert_eq!(game.object_view(give_away).zone, Zone::Hand);
    assert_eq!(game.object_view(source).zone, Zone::Hand);
    assert_eq!(game.object_view(same_name).zone, Zone::Graveyard);
    assert_eq!(game.object_view(take).zone, Zone::Graveyard);
}

#[test]
fn trawler_includes_artifact_tokens_and_their_frozen_mana_value() {
    let provider = Card::from_name("Filigree Familiar").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &TRAWLER)]);
    let mut game = scenario(P);
    spawn(&mut game, P, provider, Zone::Battlefield);
    let zero = spawn(
        &mut game,
        P,
        Card::from_catalogue_id(5487),
        Zone::Battlefield,
    );
    let copy = spawn(
        &mut game,
        P,
        Card::from_catalogue_id(5487),
        Zone::Battlefield,
    );
    let copy_ref = game.object_ref(copy);
    game.apply_temporary_copy(
        copy_ref,
        CopyRecipe::new(Card::from_name("Steel Overseer").unwrap()),
        CopyDeadline::EndOfTurn,
    );
    let land = put(&mut game, P, "Darksteel Citadel", Zone::Graveyard);
    let first = put(&mut game, P, "Disenchant", Zone::Hand);
    let second = put(&mut game, P, "Disenchant", Zone::Hand);

    cast(&mut game, first, Some(Target::Card(zero)));
    pass_pair(&mut game);
    assert!(!game.on_battlefield(zero));
    assert_eq!(game.state.pending, Pending::Priority);
    assert!(game.state.stack.is_empty());
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);

    cast(&mut game, second, Some(Target::Card(copy)));
    pass_pair(&mut game);
    assert_eq!(announced_departure(&game).object, copy_ref);
    assert_eq!(
        announced_departure(&game).facts,
        EventObjectFacts::DepartureManaValue(2)
    );
    act(&mut game, graveyard_target(land));
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Hand);
}
