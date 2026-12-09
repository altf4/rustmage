//! Exact non-targeted resolution choices for zone moves and counters.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const ANY: SacrificeFilter = SacrificeFilter {
    keywords: Keywords::NONE,
    source_only: false,
    kinds: 0,
    nonland: false,
    other: false,
    tokens: None,
    artifact_enchantment_or_token: false,
    subtype: None,
};
const PERMANENT_KINDS: u16 = 1 | 2 | 16 | 32 | 64 | 256;

const RETURN_ANOTHER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::ReturnToHand,
            players: PlayerSet::Controller,
            filter: SacrificeFilter { other: true, ..ANY },
            amount: 1,
            optional_skip: Some(0),
        }],
    }],
    ..CardRules::EMPTY
};

const RETURN_LAND: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::ReturnToHand,
            players: PlayerSet::Controller,
            filter: SacrificeFilter { kinds: 2, ..ANY },
            amount: 1,
            optional_skip: None,
        }],
    }],
    ..CardRules::EMPTY
};

const MILL_AND_RETURN: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(2)),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnGraveyardToHand {
                    kinds: PERMANENT_KINDS,
                },
                players: PlayerSet::Controller,
                filter: ANY,
                amount: 1,
                optional_skip: None,
            },
        ],
    }],
    ..CardRules::EMPTY
};

fn await_choice(game: &mut Game, player: Player) {
    for _ in 0..12 {
        if matches!(game.state.pending, Pending::EffectChoice { .. }) {
            assert_eq!(game.actor(), Some(player));
            return;
        }
        assert_eq!(game.state.pending, Pending::Priority);
        act(game, Action::Pass);
    }
    panic!("no effect choice");
}

fn defeat_battle(game: &mut Game, player: Player, battle: CardId) {
    let damage = put(game, player, "Shock", Zone::Hand);
    cast(game, damage, Some(Target::Card(battle)));
    act(game, Action::Pass);
    act(game, Action::Pass);
    assert_eq!(game.counter_count(battle, CounterKind::Defense), 0);
    assert_eq!(game.object_view(battle).zone, Zone::Battlefield);
    assert_eq!(
        game.state.stack.last().unwrap().kind,
        StackKind::SiegeDefeat
    );
    act(game, Action::Pass);
    act(game, Action::Pass);
    assert_eq!(game.object_view(battle).zone, Zone::Exile);
}

fn defeated_siege_copy(name: &str) -> (Game, ObjectView) {
    let player = Player::P0;
    let mut game = scenario(player);
    let siege = Card::from_name("@fixture/siege-front").unwrap();
    let copy = put(&mut game, player, name, Zone::Battlefield);
    let physical = game.object_view(copy).card;
    let object = game.object_ref(copy);
    game.apply_temporary_copy(object, CopyRecipe::new(siege), CopyDeadline::EndOfTurn);
    game.add_counter(copy, CounterKind::Defense, 2);
    defeat_battle(&mut game, player, copy);

    let exiled = game.object_view(copy);
    assert_eq!(exiled.card, physical);
    assert_ne!(exiled.reference, object);
    (game, exiled)
}

#[test]
fn siege_defeat_casts_the_physical_modal_cards_back_face() {
    let (mut game, exiled) = defeated_siege_copy("Gwen Stacy // Ghost-Spider");
    let object = exiled.reference;
    reject(
        &mut game,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    act(
        &mut game,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Back,
        },
    );
    pay(&mut game);
    if matches!(game.state.pending, Pending::ResolutionCasts { .. }) {
        act(&mut game, Action::FinishResolutionCasts);
    }
    settle(&mut game);
    let transformed = game.object_view(exiled.id);
    assert_eq!(transformed.card, exiled.card.back_face().unwrap());
    assert_eq!(transformed.zone, Zone::Battlefield);
}

#[test]
fn siege_defeat_leaves_a_single_faced_copy_in_exile() {
    let (mut game, exiled) = defeated_siege_copy("Bear Cub");
    assert_eq!(game.state.pending, Pending::Priority);
    reject(
        &mut game,
        Action::CastExiledDuringResolution {
            object: exiled.reference,
            face: CastFace::Normal,
        },
    );
}

#[test]
fn siege_defeat_offers_a_transforming_back_face_in_owned_branches() {
    let player = Player::P1;
    let mut game = scenario(player);
    let siege = put(&mut game, player, "@fixture/siege-front", Zone::Battlefield);
    let back = game.object_view(siege).card.back_face().unwrap();
    game.add_counter(siege, CounterKind::Defense, 2);
    defeat_battle(&mut game, player, siege);

    let object = game.object_ref(siege);
    let cast = Action::CastExiledDuringResolution {
        object,
        face: CastFace::Back,
    };
    reject(
        &mut game,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == cast)
        .unwrap();
    let mut indexed = game.clone();
    let saved = game.snapshot();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, cast);
    assert_eq!(game.snapshot(), indexed.snapshot());
    pay(&mut game);
    let receipt = game.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(
        (receipt.method, receipt.payment),
        (CastMethod::Free, [0; 6])
    );
    if matches!(game.state.pending, Pending::ResolutionCasts { .. }) {
        act(&mut game, Action::FinishResolutionCasts);
    }
    settle(&mut game);
    let transformed = game.object_view(siege);
    assert_eq!(
        (transformed.card, transformed.zone),
        (back, Zone::Battlefield)
    );

    game.restore(&saved).unwrap();
    act(&mut game, Action::FinishResolutionCasts);
    assert_eq!(game.object_view(siege).zone, Zone::Exile);
}

const PAID_TRANSFORM: &[ActivatedAbility] = &[ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    exhaust: false,
    guard: ActivationGuard::Always,
    cost: ActivationCost {
        generic: 1,
        mana_component: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::TransformSource],
    sorcery: false,
    once_per_turn: false,
}];
const TRANSFORM_BATTLE: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: PAID_TRANSFORM,
    extras: &CardExtras {
        battle_defense: 5,
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const TRANSFORM_CREATURE: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: PAID_TRANSFORM,
    ..CardRules::EMPTY
};

fn pay_for_transform(game: &mut Game, player: Player, card: CardId) {
    let remaining_mana =
        |game: &Game| -> u32 { game.state.players[player.index()].mana.iter().sum() };
    let before = remaining_mana(game);
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(game);
    settle(game);
    assert_eq!(remaining_mana(game), before - 1);
}

#[test]
fn transform_copy_round_trips_between_battle_and_creature_faces() {
    let front = Card::from_name("@fixture/siege-front").unwrap();
    let back = front.back_face().unwrap();
    let _scope =
        fixture_rules::activate(&[(front, &TRANSFORM_BATTLE), (back, &TRANSFORM_CREATURE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    game.stage_copy_creation(player, CopyRecipe::new(front), 1);
    assert!(!game.advance_entries());
    let original = game
        .observe(player)
        .objects
        .into_iter()
        .find(|object| object.is_token())
        .unwrap();
    let object = original.reference;
    assert_eq!((original.card, original.zone), (front, Zone::Battlefield));
    assert_eq!(original.battle_protector, Some(player.other()));
    assert_eq!(game.counter_count(object.card, CounterKind::Defense), 5);

    for (card, transforms, back_up) in [(back, 1, true), (front, 2, false)] {
        if !back_up {
            game.state.objects[object.card as usize].summoning_sick = false;
            game.state.step = Step::Attackers;
            game.state.pending = Pending::Attackers;
            act(&mut game, Action::Attack { card: object.card });
            act(&mut game, Action::FinishAttackers);
            assert!(
                game.state
                    .attackers
                    .iter()
                    .any(|row| row.card == object.card)
            );
        }
        pay_for_transform(&mut game, player, object.card);
        let view = game.object_view(object.card);
        assert_eq!((view.card, view.zone), (card, Zone::Battlefield));
        assert_eq!((view.reference, view.owner), (object, player));
        assert!(view.is_token());
        assert_eq!(game.counter_count(view.id, CounterKind::Defense), 5);
        let face = view.face.unwrap();
        assert_eq!(
            (face.physical_card, face.back, face.transforms),
            (front, back_up, transforms)
        );
    }
    assert!(game.state.attackers.is_empty());
    assert_eq!(
        game.object_view(object.card).battle_protector,
        Some(player.other())
    );
}

#[test]
fn transform_copy_cannot_turn_to_a_kindred_instant_face() {
    let front = Card::from_name("@fixture/siege-front").unwrap();
    let kindred_instant = Card::from_name("Crib Swap").unwrap();
    let _scope = fixture_rules::activate(&[(front, &TRANSFORM_BATTLE)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let recipe = CopyRecipe::new(front).with_faces(copies::CopyFaces::Double {
        physical_front: front,
        front,
        back: kindred_instant,
        back_up: false,
    });
    game.stage_copy_creation(player, recipe, 1);
    assert!(!game.advance_entries());
    let original = game
        .observe(player)
        .objects
        .into_iter()
        .find(|object| object.is_token())
        .unwrap();

    pay_for_transform(&mut game, player, original.id);
    let view = game.object_view(original.id);
    assert_eq!(
        (view.card, view.reference, view.zone),
        (front, original.reference, Zone::Battlefield)
    );
    assert_eq!(view.face.unwrap().transforms, 0);
}

#[test]
fn optional_bounce_chooses_another_controlled_incarnation_and_returns_to_owner() {
    let source_name = "Bear Cub";
    let player = Player::P0;
    let opponent = player.other();
    let _rules =
        fixture_rules::activate(&[(Card::from_name(source_name).unwrap(), &RETURN_ANOTHER)]);
    let mut parent = scenario(player);
    let source = put(&mut parent, player, source_name, Zone::Hand);
    let stolen = put(&mut parent, opponent, "Llanowar Elves", Zone::Battlefield);
    parent.state.objects[stolen as usize].controller = player;
    parent.state.objects[stolen as usize].gained_keywords = Keywords::PROTECTION_EVERYTHING;
    let opposing = put(&mut parent, opponent, "Grizzly Bears", Zone::Battlefield);
    let land = put(&mut parent, player, "Forest", Zone::Battlefield);
    let stale = parent.object_ref(land);
    parent.move_object(land, Zone::Exile);
    parent.move_object(land, Zone::Battlefield);
    assert_ne!(stale, parent.object_ref(land));
    cast(&mut parent, source, None);
    await_choice(&mut parent, player);
    assert!(
        parent
            .state
            .resolving
            .as_ref()
            .unwrap()
            .item
            .targets
            .is_empty()
    );

    let selected = parent.object_ref(stolen);
    let bounce = Action::ChooseEffectObject { object: selected };
    let decline = Action::ChooseOptional { accept: false };
    for viewer in [player, opponent] {
        let view = parent.observe(viewer).effect_choice.unwrap();
        assert!(view.optional);
        assert_eq!(view.kind, EffectChoiceKind::ReturnToHand);
        assert_eq!(view.candidates, vec![selected, parent.object_ref(land)]);
        assert!(view.inspected_cards.is_none());
    }
    let actions = parent.legal_actions();
    assert_eq!(actions.len(), 4);
    assert!(actions.contains(&decline));
    for invalid in [
        stale,
        parent.object_ref(source),
        parent.object_ref(opposing),
    ] {
        reject(&mut parent, Action::ChooseEffectObject { object: invalid });
    }
    reject(&mut parent, Action::Sacrifice { object: selected });
    reject(&mut parent, Action::ChooseOptional { accept: true });
    let wire = serde_json::to_value(&bounce).unwrap();
    assert_eq!(wire["kind"], "ChooseEffectObject");
    assert_eq!(serde_json::from_value::<Action>(wire).unwrap(), bounce);

    let saved = parent.snapshot();
    let revision = parent.revision();
    let index = actions.iter().position(|action| *action == bounce).unwrap();
    let mut raw = parent.clone();
    let mut indexed = parent.clone();
    drop(parent);
    assert_eq!(raw.apply(opponent, bounce.clone()), Err(Error::WrongActor));
    assert_eq!(raw.snapshot(), saved);
    act(&mut raw, bounce);
    indexed.apply_index(player, revision, index).unwrap();
    settle(&mut raw);
    settle(&mut indexed);
    assert_eq!(raw.snapshot(), indexed.snapshot());
    let returned = raw.object_view(stolen);
    assert_eq!((returned.zone, returned.owner), (Zone::Hand, opponent));
    assert_ne!(returned.reference, selected);
    assert_eq!(raw.object_view(source).zone, Zone::Battlefield);

    raw.restore(&saved).unwrap();
    act(&mut raw, decline);
    settle(&mut raw);
    assert_eq!(raw.object_view(stolen).zone, Zone::Battlefield);
    assert_eq!(raw.object_view(stolen).controller, player);
    assert_eq!(indexed.object_view(stolen).zone, Zone::Hand);
}

#[test]
fn end_step_bounce_requires_a_controlled_land_when_available() {
    let source_name = "Bear Cub";
    let player = Player::P0;
    let _rules = fixture_rules::activate(&[(Card::from_name(source_name).unwrap(), &RETURN_LAND)]);
    for eligible in [true, false] {
        let mut game = scenario(player);
        let source = put(&mut game, player, source_name, Zone::Battlefield);
        let land = put(&mut game, player.other(), "Island", Zone::Battlefield);
        let other_land = put(&mut game, player.other(), "Forest", Zone::Battlefield);
        if eligible {
            game.state.objects[land as usize].controller = player;
        }
        let chosen = game.object_ref(land);
        game.state.step = Step::Main2;
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.state.step, Step::End);
        assert_eq!(game.state.stack.len(), 1);
        if eligible {
            await_choice(&mut game, player);
            let action = Action::ChooseEffectObject { object: chosen };
            assert_eq!(game.legal_actions(), vec![Action::Concede, action.clone()]);
            reject(&mut game, Action::ChooseOptional { accept: false });
            act(&mut game, action);
        }
        settle(&mut game);
        assert_eq!(game.object_view(source).zone, Zone::Battlefield);
        assert_eq!(game.object_view(other_land).zone, Zone::Battlefield);
        assert_eq!(
            game.object_view(land).zone,
            if eligible {
                Zone::Hand
            } else {
                Zone::Battlefield
            }
        );
        assert_eq!(game.object_view(land).owner, player.other());
    }
}

#[test]
fn mill_then_recover_chooses_any_owned_permanent_card_in_graveyard() {
    let source_name = "Bear Cub";
    let player = Player::P1;
    let opponent = player.other();
    let _rules =
        fixture_rules::activate(&[(Card::from_name(source_name).unwrap(), &MILL_AND_RETURN)]);
    let mut game = scenario(player);
    let source = put(&mut game, player, source_name, Zone::Hand);
    let existing = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
    let battle = spawn(
        &mut game,
        player,
        Card::from_name("@fixture/siege-front").unwrap(),
        Zone::Graveyard,
    );
    let opposing = put(&mut game, opponent, "Grizzly Bears", Zone::Graveyard);
    let hidden = put(&mut game, player, "Island", Zone::Hand);
    let instant = put(&mut game, player, "Shock", Zone::Library);
    let land = put(&mut game, player, "Forest", Zone::Library);
    let from_library = game.object_ref(land);
    cast(&mut game, source, None);
    await_choice(&mut game, player);
    assert!(
        game.state
            .resolving
            .as_ref()
            .unwrap()
            .item
            .targets
            .is_empty()
    );
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
    assert_eq!(game.object_view(instant).zone, Zone::Graveyard);

    let candidates = [existing, battle, land].map(|id| game.object_ref(id));
    for viewer in [player, opponent] {
        let view = game.observe(viewer).effect_choice.unwrap();
        assert!(!view.optional);
        assert_eq!(
            view.kind,
            EffectChoiceKind::ReturnGraveyardToHand {
                kinds: PERMANENT_KINDS
            }
        );
        assert_eq!(view.candidates, candidates);
        assert!(view.inspected_cards.is_none());
    }
    let invalid = [opposing, instant, hidden, source].map(|id| game.object_ref(id));
    for object in invalid.into_iter().chain([from_library]) {
        reject(&mut game, Action::SelectGraveyardReturn { object });
    }
    reject(&mut game, Action::FinishGraveyardReturn);
    let actions = game.legal_actions();
    assert_eq!(actions.len(), candidates.len() + 1);

    let before = game.snapshot();
    for (id, object) in [existing, battle, land].into_iter().zip(candidates) {
        game.restore(&before).unwrap();
        let revision = game.revision();
        let action = Action::SelectGraveyardReturn { object };
        let index = actions.iter().position(|legal| *legal == action).unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(player, revision, index).unwrap();
        act(&mut game, action);
        settle(&mut game);
        settle(&mut indexed);
        assert_eq!(game.snapshot(), indexed.snapshot());
        let returned = game.object_view(id);
        assert_eq!((returned.zone, returned.owner), (Zone::Hand, player));
        assert_ne!(returned.reference, object);
        for other in [existing, battle, land, opposing, instant] {
            if other != id {
                assert_eq!(game.object_view(other).zone, Zone::Graveyard);
            }
        }
    }
}

const STUN_CHOICE: EffectChoiceKind = EffectChoiceKind::CountersOnTarget {
    group: 0,
    kind: CounterKind::Stun,
    amount: 1,
};

const TAP_AND_CHOOSE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Creature,
            min: 0,
            max: 3,
        }),
        &[
            Instruction::Tap,
            Instruction::ChooseObjects {
                kind: STUN_CHOICE,
                players: PlayerSet::Controller,
                filter: ANY,
                amount: 1,
                optional_skip: None,
            },
            Instruction::GainLife(PlayerSet::Controller, 1),
        ],
    ),
    ..CardRules::EMPTY
};

const TAPPED_HEXPROOF: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledTappedKeywords {
            other: true,
            keywords: Keywords::HEXPROOF,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn choose_a_surviving_target_after_tapping_even_if_now_hexproof() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Opt").unwrap(), &TAP_AND_CHOOSE),
        (Card::HillGiant, &TAPPED_HEXPROOF),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut parent = scenario(player);
    let spell = put(&mut parent, player, "Opt", Zone::Hand);
    let already_tapped = put(&mut parent, player, "Grizzly Bears", Zone::Battlefield);
    parent.state.objects[already_tapped as usize].tapped = true;
    let newly_tapped = put(&mut parent, opponent, "Llanowar Elves", Zone::Battlefield);
    let departing = put(&mut parent, opponent, "Bear Cub", Zone::Battlefield);
    let provider = put(&mut parent, opponent, "Hill Giant", Zone::Battlefield);
    assert!(!parent.keywords(newly_tapped).contains(Keywords::HEXPROOF));
    announce(
        &mut parent,
        spell,
        &[already_tapped, newly_tapped, departing].map(Target::Card),
    );
    let stale = parent.object_ref(departing);
    parent.move_object(departing, Zone::Exile);
    parent.move_object(departing, Zone::Battlefield);
    await_choice(&mut parent, player);

    let first = parent.object_ref(already_tapped);
    let second = parent.object_ref(newly_tapped);
    let action = Action::ChooseEffectObject { object: second };
    for viewer in [player, opponent] {
        let view = parent.observe(viewer).effect_choice.unwrap();
        assert_eq!(view.kind, STUN_CHOICE);
        assert_eq!(view.candidates, [first, second]);
        assert!(!view.optional);
    }
    assert!(parent.object_view(newly_tapped).tapped);
    assert!(parent.keywords(newly_tapped).contains(Keywords::HEXPROOF));
    assert!(!parent.object_view(departing).tapped);
    assert!(!parent.object_view(provider).tapped);
    assert_eq!(parent.counter_count(newly_tapped, CounterKind::Stun), 0);
    let invalid = [
        parent.object_ref(departing),
        parent.object_ref(provider),
        stale,
    ];
    for object in invalid {
        reject(&mut parent, Action::ChooseEffectObject { object });
    }
    reject(&mut parent, Action::ChooseOptional { accept: false });
    reject(
        &mut parent,
        Action::ChooseTarget {
            target: Target::Card(newly_tapped),
        },
    );

    let saved = parent.snapshot();
    let revision = parent.revision();
    let index = parent
        .legal_actions()
        .iter()
        .position(|legal| *legal == action)
        .unwrap();
    let mut raw = parent.clone();
    let mut indexed = parent.clone();
    drop(parent);
    act(&mut raw, action);
    indexed.apply_index(player, revision, index).unwrap();
    settle(&mut raw);
    settle(&mut indexed);
    assert_eq!(raw.snapshot(), indexed.snapshot());
    assert_eq!(raw.state.players[player.index()].life, 21);
    assert_eq!(raw.counter_count(already_tapped, CounterKind::Stun), 0);
    assert_eq!(raw.counter_count(newly_tapped, CounterKind::Stun), 1);
    assert_eq!(raw.counter_count(departing, CounterKind::Stun), 0);

    raw.restore(&saved).unwrap();
    act(&mut raw, Action::ChooseEffectObject { object: first });
    settle(&mut raw);
    assert_eq!(raw.counter_count(already_tapped, CounterKind::Stun), 1);
    assert_eq!(raw.counter_count(newly_tapped, CounterKind::Stun), 0);
    assert_eq!(indexed.counter_count(newly_tapped, CounterKind::Stun), 1);

    raw.untap_objects(&[already_tapped], untap_rules::UntapCause::Effect);
    assert_eq!(raw.counter_count(already_tapped, CounterKind::Stun), 0);
    assert!(raw.object_view(already_tapped).tapped);
    raw.untap_objects(&[already_tapped], untap_rules::UntapCause::Effect);
    assert!(!raw.object_view(already_tapped).tapped);
}

#[test]
fn no_announced_targets_resolves_but_all_invalid_targets_stop_the_program() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &TAP_AND_CHOOSE)]);
    let player = Player::P1;
    for announce_target in [false, true] {
        let mut game = scenario(player);
        let spell = put(&mut game, player, "Opt", Zone::Hand);
        let creature = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        if announce_target {
            announce(&mut game, spell, &[Target::Card(creature)]);
            game.move_object(creature, Zone::Exile);
            game.move_object(creature, Zone::Battlefield);
        } else {
            announce(&mut game, spell, &[]);
        }
        settle(&mut game);
        assert!(!game.object_view(creature).tapped);
        assert_eq!(game.counter_count(creature, CounterKind::Stun), 0);
        assert_eq!(
            game.state.players[player.index()].life,
            if announce_target { 20 } else { 21 }
        );
    }
}

#[test]
fn chosen_target_uses_counter_prohibition_and_resumable_replacements() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &TAP_AND_CHOOSE)]);
    let player = Player::P1;
    for prohibited in [false, true] {
        let mut game = scenario(player);
        let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let replacement = if prohibited {
            let aura = put(&mut game, player, "Blossombind", Zone::Hand);
            cast(&mut game, aura, Some(Target::Card(creature)));
            settle(&mut game);
            None
        } else {
            let first = put(&mut game, player, "Doubling Season", Zone::Battlefield);
            put(&mut game, player, "Doubling Season", Zone::Battlefield);
            Some(game.object_ref(first))
        };
        let spell = put(&mut game, player, "Opt", Zone::Hand);
        announce(&mut game, spell, &[Target::Card(creature)]);
        await_choice(&mut game, player);
        let object = game.object_ref(creature);
        let action = Action::ChooseEffectObject { object };
        assert_eq!(game.legal_actions(), vec![Action::Concede, action.clone()]);
        act(&mut game, action);
        if let Some(source) = replacement {
            assert_eq!(game.state.pending, Pending::Replacement { player });
            assert_eq!(game.state.players[player.index()].life, 20);
            assert_eq!(game.counter_count(creature, CounterKind::Stun), 0);
            act(&mut game, Action::ChooseReplacement { source, ability: 1 });
        }
        settle(&mut game);
        assert!(game.object_view(creature).tapped);
        assert_eq!(
            game.counter_count(creature, CounterKind::Stun),
            if prohibited { 0 } else { 4 }
        );
        assert_eq!(game.state.players[player.index()].life, 21);
    }
}

const LORE_CHOICE: EffectChoiceKind =
    EffectChoiceKind::RemoveLoreForSourceCounters(CounterKind::PlusOne);

const ATTACK_FOR_LORE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseObjects {
            kind: LORE_CHOICE,
            players: PlayerSet::Controller,
            filter: ANY,
            amount: 0,
            optional_skip: None,
        }],
    }],
    ..CardRules::EMPTY
};

fn lore_saga(game: &mut Game, owner: Player, lore: u64) -> CardId {
    let saga = put(game, owner, "Awaken the Honored Dead", Zone::Battlefield);
    game.set_counters(saga, Counters::of(CounterKind::Lore, lore));
    saga
}

fn attack_for_lore(game: &mut Game, source: CardId) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(game, Action::Attack { card: source });
    act(game, Action::FinishAttackers);
}

#[test]
fn lore_removal_chooses_any_subset_of_distinct_controlled_sagas() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &ATTACK_FOR_LORE)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut parent = scenario(player);
    let source = put(&mut parent, player, "Grizzly Bears", Zone::Battlefield);
    parent.set_counters(source, Counters::of(CounterKind::Lore, 1));
    let protected = lore_saga(&mut parent, player, 2);
    parent.state.objects[protected as usize].gained_keywords = Keywords::PROTECTION_EVERYTHING;
    let stolen = lore_saga(&mut parent, opponent, 1);
    parent.state.objects[stolen as usize].controller = player;
    let opposing = lore_saga(&mut parent, opponent, 2);
    let empty = lore_saga(&mut parent, player, 0);
    let enchantment = TargetRule::Object {
        zone: TargetZone::Battlefield,
        kinds: 32,
        relation: 0,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    };
    for (saga, targetable) in [(protected, false), (stolen, true)] {
        assert_eq!(
            parent.activation_target_matches(
                enchantment,
                player,
                parent.object_ref(source),
                Target::Card(saga),
            ),
            targetable
        );
    }
    attack_for_lore(&mut parent, source);
    await_choice(&mut parent, player);

    let candidates = [protected, stolen].map(|id| parent.object_ref(id));
    for viewer in [player, opponent] {
        let view = parent.observe(viewer).effect_choice.unwrap();
        assert_eq!(view.kind, LORE_CHOICE);
        assert_eq!(view.candidates, candidates);
        assert_eq!(view.amount, 2);
        assert_eq!(view.required, [0, 0]);
        assert!(view.optional);
    }
    for object in [opposing, empty, source].map(|id| parent.object_ref(id)) {
        reject(&mut parent, Action::ChooseEffectObject { object });
    }
    reject(&mut parent, Action::ChooseOptional { accept: false });

    let initial = parent.snapshot();
    let mut raw = parent.clone();
    let mut indexed = parent.clone();
    drop(parent);
    for action in [
        Action::ChooseEffectObject {
            object: candidates[0],
        },
        Action::ChooseEffectObject {
            object: candidates[1],
        },
        Action::FinishEffectChoice,
    ] {
        let revision = indexed.revision();
        let index = indexed
            .legal_actions()
            .iter()
            .position(|legal| *legal == action)
            .unwrap();
        act(&mut raw, action.clone());
        indexed.apply_index(player, revision, index).unwrap();
        assert_eq!(raw.snapshot(), indexed.snapshot());
        if matches!(action, Action::ChooseEffectObject { .. }) {
            reject(&mut raw, action);
            assert_eq!(raw.counter_count(protected, CounterKind::Lore), 2);
            assert_eq!(raw.counter_count(stolen, CounterKind::Lore), 1);
            assert_eq!(raw.counter_count(source, CounterKind::PlusOne), 0);
        }
    }
    settle(&mut raw);
    settle(&mut indexed);
    assert_eq!(raw.snapshot(), indexed.snapshot());
    assert_eq!(raw.counter_count(protected, CounterKind::Lore), 1);
    assert_eq!(raw.counter_count(stolen, CounterKind::Lore), 0);
    assert_eq!(raw.counter_count(opposing, CounterKind::Lore), 2);
    assert_eq!(raw.counter_count(source, CounterKind::Lore), 1);
    assert_eq!(raw.counter_count(source, CounterKind::PlusOne), 2);
    assert_eq!(raw.state.players[player.index()].library.len(), 8);

    raw.restore(&initial).unwrap();
    act(&mut raw, Action::FinishEffectChoice);
    settle(&mut raw);
    assert_eq!(raw.counter_count(protected, CounterKind::Lore), 2);
    assert_eq!(raw.counter_count(stolen, CounterKind::Lore), 1);
    assert_eq!(raw.counter_count(source, CounterKind::PlusOne), 0);

    indexed.move_object(stolen, Zone::Exile);
    indexed.move_object(empty, Zone::Exile);
    indexed.begin_step(Step::Main1);
    indexed.give_priority();
    indexed.prepare_triggers();
    settle(&mut indexed);
    assert_eq!(indexed.counter_count(protected, CounterKind::Lore), 2);
    assert_eq!(indexed.state.players[player.index()].library.len(), 5);
}

#[test]
fn lore_reward_counts_actual_removals_and_requires_the_original_source() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &ATTACK_FOR_LORE)]);
    let player = Player::P1;
    for stale_source in [false, true] {
        let mut game = scenario(player);
        let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let original = game.object_ref(source);
        let retained = lore_saga(&mut game, player, 2);
        let departing = lore_saga(&mut game, player, 1);
        put(&mut game, player, "Doubling Season", Zone::Battlefield);
        attack_for_lore(&mut game, source);
        if stale_source {
            game.move_object(source, Zone::Exile);
            game.move_object(source, Zone::Battlefield);
            assert_ne!(game.object_ref(source), original);
        }
        await_choice(&mut game, player);
        for object in [retained, departing].map(|id| game.object_ref(id)) {
            act(&mut game, Action::ChooseEffectObject { object });
        }
        game.move_object(departing, Zone::Exile);
        act(&mut game, Action::FinishEffectChoice);
        settle(&mut game);
        assert_eq!(game.counter_count(retained, CounterKind::Lore), 1);
        assert_eq!(game.object_view(departing).zone, Zone::Exile);
        assert_eq!(
            game.counter_count(source, CounterKind::PlusOne),
            if stale_source { 0 } else { 2 }
        );
    }
}
