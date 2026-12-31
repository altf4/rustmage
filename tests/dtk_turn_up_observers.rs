//! Exact face-up event consumers in the graveyard and on the battlefield.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const GRAVEYARD_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::PermanentYouControlTurnedFaceUp,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::MayReturnGraveyardSourceFaceUpOrDown],
    }],
    ..CardRules::EMPTY
};

const BATTLEFIELD_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OtherControlledCreatureTurnedFaceUp,
        targets: TargetPlan::NONE,
        program: &[Instruction::put_counters(
            Subject::Event,
            CounterKind::PlusOne,
            2,
        )],
    }],
    ..CardRules::EMPTY
};

const TURN_UP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
        &[Instruction::TurnTargetFaceUp],
    ),
    ..CardRules::EMPTY
};

fn manifest(game: &mut Game, player: Player, card: Card) -> ObjectRef {
    let id = spawn(game, player, card, Zone::Library);
    let entry = game.manifest_entry(game.object_ref(id), player).unwrap();
    game.stage_entries(vec![entry], None);
    assert!(!game.advance_entries());
    let object = game.object_ref(id);
    assert!(game.is_face_down(object));
    object
}

fn turn_up(game: &mut Game, object: ObjectRef) {
    choose(
        game,
        |action| matches!(action, Action::BeginFaceUp { object: candidate, .. } if *candidate == object),
    );
    choose(game, |action| matches!(action, Action::PayFaceUp { .. }));
}

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn graveyard_source_return_owns_the_exact_public_alternatives() {
    let creature = Card::from_name("Grizzly Bears").unwrap();
    let effect = Card::from_name("Opt").unwrap();
    let _fixture = fixture_rules::activate(&[(creature, &GRAVEYARD_OBSERVER), (effect, &TURN_UP)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let graveyard = spawn(&mut game, player, creature, Zone::Graveyard);
    let other_graveyard = spawn(&mut game, player.other(), creature, Zone::Graveyard);
    let battlefield = spawn(&mut game, player, creature, Zone::Battlefield);
    let source = game.object_ref(graveyard);
    let artifact = Card::from_name("Candy Trail").unwrap();
    let face = manifest(&mut game, player, artifact);
    let spell = spawn(&mut game, player, effect, Zone::Hand);

    // A noncreature permanent still causes this graveyard trigger.
    cast(&mut game, spell, Some(Target::Card(face.card)));
    passes(&mut game);
    assert_eq!(game.object_view(face.card).card, artifact);
    assert!(!game.object_view(face.card).is_creature());
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(game.state.stack[0].source.unwrap().object, source);

    let mut stale = game.clone();
    stale.move_object(graveyard, Zone::Exile);
    stale.move_object(graveyard, Zone::Graveyard);
    passes(&mut stale);
    assert_eq!(stale.state.pending, Pending::Priority);
    assert_ne!(stale.object_ref(graveyard), source);
    assert_eq!(stale.object_view(graveyard).zone, Zone::Graveyard);

    passes(&mut game);
    let choice = game.observe(player.other()).effect_choice.unwrap();
    assert_eq!(
        choice.kind,
        EffectChoiceKind::ReturnGraveyardSourceFaceUpOrDown
    );
    assert_eq!(choice.candidates, [source]);
    assert!(choice.optional);
    let saved = game.snapshot();

    let mut declined = game.clone();
    act(&mut declined, Action::FinishEffectChoice);
    assert_eq!(declined.object_ref(graveyard), source);
    assert_eq!(declined.object_view(graveyard).zone, Zone::Graveyard);

    for face_down in [false, true] {
        game.restore(&saved).unwrap();
        let action = Action::ChooseGraveyardSourceReturn { face_down };
        let index = game
            .legal_actions()
            .iter()
            .position(|item| item == &action)
            .unwrap();
        let mut indexed = game.clone();
        act(&mut game, action);
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        assert_eq!(indexed.snapshot(), game.snapshot());
        let object = game.object_ref(graveyard);
        assert_ne!(object, source);
        assert_eq!(game.object_view(graveyard).zone, Zone::Battlefield);
        assert_eq!(game.object_view(other_graveyard).zone, Zone::Graveyard);
        assert_eq!(game.object_view(battlefield).zone, Zone::Battlefield);
        assert_eq!(game.is_face_down(object), face_down);
        assert_eq!(game.counter_count(graveyard, CounterKind::PlusOne), 0);
        if face_down {
            let known = game.observe(player.other()).face_down_permanents[0];
            assert_eq!(known.cause, FaceDownCause::OtherEffect);
            assert_eq!(known.object, object);
            assert_eq!(known.underlying, Some(creature));
            assert_eq!(stats(&game, graveyard), (2, 2));
        } else {
            assert_eq!(stats(&game, graveyard), (3, 3));
        }
    }
}

#[test]
fn another_creature_turn_up_rechecks_kind_and_incarnation() {
    let ambusher = Card::from_name("Air Elemental").unwrap();
    let witness = Card::from_name("Hill Giant").unwrap();
    let effect = Card::from_name("Opt").unwrap();
    let _fixture =
        fixture_rules::activate(&[(ambusher, &BATTLEFIELD_OBSERVER), (effect, &TURN_UP)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let observer = manifest(&mut game, player, ambusher);
    turn_up(&mut game, observer);
    assert!(game.state.stack.is_empty());

    let opposing = manifest(&mut game, player.other(), witness);
    let spell = spawn(&mut game, player, effect, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(opposing.card)));
    settle(&mut game);
    assert_eq!(game.counter_count(opposing.card, CounterKind::PlusOne), 0);

    let turned = manifest(&mut game, player, witness);
    turn_up(&mut game, turned);
    assert_eq!(game.state.stack.len(), 1);
    assert!(game.state.stack[0].targets.is_empty());

    let mut different_kind = game.clone();
    let aura = put(
        &mut different_kind,
        player,
        "Imprisoned in the Moon",
        Zone::Battlefield,
    );
    different_kind.state.objects[aura as usize].attached_to = Some(turned);
    assert!(!different_kind.object_view(turned.card).is_creature());
    settle(&mut different_kind);
    assert_eq!(
        different_kind.counter_count(turned.card, CounterKind::PlusOne),
        0
    );

    let mut different_incarnation = game.clone();
    different_incarnation.move_object(turned.card, Zone::Exile);
    different_incarnation.move_object(turned.card, Zone::Battlefield);
    settle(&mut different_incarnation);
    assert_eq!(
        different_incarnation.counter_count(turned.card, CounterKind::PlusOne),
        0
    );

    settle(&mut game);
    assert_eq!(game.counter_count(turned.card, CounterKind::PlusOne), 2);
    assert_eq!(game.counter_count(observer.card, CounterKind::PlusOne), 0);
}
