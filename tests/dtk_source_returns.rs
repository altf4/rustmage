//! Exact physical source returns after a resolving ability exiles a permanent.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
};

const MEGAMORPH_COST: ManaCost = ManaCost::with_symbols(4, &[ChoiceColor::Blue]);

const fn blink(state: SourceReturnState) -> ActivatedAbility {
    ActivatedAbility {
        cost: ActivationCost {
            mana: ManaCost::BLUE,
            ..ActivationCost::ZERO
        },
        program: match state {
            SourceReturnState::Tapped => &[Instruction::ExileBattlefieldSourceReturnToOwner(
                SourceReturnState::Tapped,
            )],
            SourceReturnState::FaceDown => &[Instruction::ExileBattlefieldSourceReturnToOwner(
                SourceReturnState::FaceDown,
            )],
        },
        targets: TargetPlan::NONE,
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cycling: false,
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
    }
}

const TAPPED: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[blink(SourceReturnState::Tapped)],
    ..CardRules::EMPTY
};

const DOWN: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    extras: &CardExtras {
        morph: Some(MorphSpec {
            mana: MEGAMORPH_COST,
            megamorph: true,
        }),
        ..CardExtras::EMPTY
    },
    activated: &[blink(SourceReturnState::FaceDown)],
    ..CardRules::EMPTY
};

fn activate(game: &mut Game, card: CardId) {
    choose(game, |action| {
        matches!(
            action,
            Action::Activate { card: source, ability: 0, .. }
                | Action::AnnounceActivate { card: source, ability: 0, .. } if *source == card
        )
    });
    if game.state.announcing.is_some() {
        pay(game);
    }
}

#[test]
fn source_blinks_return_to_owner_tapped_or_plain_face_down() {
    let card = Card::from_name("Air Elemental").unwrap();
    let owner = Player::P1;
    let controller = owner.other();
    for (returned_down, rules) in [(false, &TAPPED), (true, &DOWN)] {
        let _fixture = fixture_rules::activate(&[(card, rules)]);
        let mut game = scenario(controller);
        let id = spawn(&mut game, owner, card, Zone::Battlefield);
        let old = game.object_ref(id);
        game.change_controller(old, controller);
        game.state.objects[id as usize]
            .counters
            .add(CounterKind::PlusOne, 1);
        activate(&mut game, id);
        activate(&mut game, id);

        let mut prevented = game.clone();
        with_prevented_zone_move(old, || settle(&mut prevented));
        assert_eq!(prevented.object_ref(id), old);
        assert_eq!(prevented.object_view(id).controller, controller);

        // The top activation acts on the old source. The second activation
        // remains on the stack and cannot exile its new battlefield incarnation.
        settle(&mut game);
        let view = game.object_view(id);
        assert_eq!(view.zone, Zone::Battlefield);
        assert_eq!(view.controller, owner);
        assert_eq!(view.reference.generation, old.generation + 2);
        assert_eq!(view.tapped, !returned_down);
        assert_eq!(game.counter_count(id, CounterKind::PlusOne), 0);
        if returned_down {
            assert_eq!(stats(&game, id), (2, 2));
            let face = game.observe(owner.other()).face_down_permanents[0];
            assert_eq!(face.object, view.reference);
            assert_eq!(face.cause, FaceDownCause::OtherEffect);
            assert_eq!(face.underlying, Some(card));
            assert!(game.is_face_down(view.reference));
            act(&mut game, Action::Pass);
            assert_eq!(game.actor(), Some(owner));
            let ordinary = Action::BeginFaceUp {
                object: view.reference,
                cost: card.cost_options().next().unwrap(),
            };
            reject(&mut game, ordinary);
            act(
                &mut game,
                Action::BeginMorphFaceUp {
                    object: view.reference,
                    cost: MEGAMORPH_COST,
                },
            );
            choose(&mut game, |action| {
                matches!(action, Action::PayFaceUp { .. })
            });
            assert_eq!(game.counter_count(id, CounterKind::PlusOne), 1);
        } else {
            assert_eq!(view.card, card);
            assert!(!game.is_face_down(view.reference));
        }
    }
}
