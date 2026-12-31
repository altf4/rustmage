//! Aura reattachment reads the exact entrant and performs a non-targeted move.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardRules, one},
        *,
    },
    engine::*,
};

const TRANSFER: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec {
        kinds: CREATURE_KIND,
        relation: CastRelation::Any,
    }),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Control,
        fragments: &[StaticAbilityFragment::ControlAttached],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Enters {
            relation: CastRelation::Opponent,
            other: false,
            predicate: EntryPredicate::kinds(CREATURE_KIND),
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AttachSourceAuraTo(
            AttachmentRecipient::Entering,
        )],
    }],
    ..CardRules::EMPTY
};

const HEXPROOF: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::HEXPROOF,
    ..CardRules::EMPTY
};

const PROTECTED: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::protection_from_color(ChoiceColor::Blue),
    ..CardRules::EMPTY
};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn aura_moves_to_exact_untargeted_entrant_without_releasing_a_legal_bearer_on_failure() {
    let aura_card = Card::from_name("Curious Obsession").unwrap();
    let hexproof = Card::from_name("Hill Giant").unwrap();
    let protected = Card::from_name("Air Elemental").unwrap();
    let _fixture = fixture_rules::activate(&[
        (aura_card, &TRANSFER),
        (hexproof, &HEXPROOF),
        (protected, &PROTECTED),
    ]);
    let controller = Player::P0;
    let opponent = controller.other();
    let mut game = scenario(controller);
    let original = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let original_ref = game.object_ref(original);
    let aura = spawn(&mut game, controller, aura_card, Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(original)));
    settle(&mut game);
    let aura_ref = game.object_ref(aura);
    assert_eq!(game.object_view(original).controller, controller);
    assert_eq!(game.object_view(aura).attached_to, Some(original_ref));

    game.state.active = opponent;
    game.give_priority();
    let barred = spawn(&mut game, opponent, protected, Zone::Hand);
    cast(&mut game, barred, None);
    passes(&mut game);
    assert_eq!(game.state.stack.len(), 1);
    assert!(game.state.stack[0].targets.is_empty());
    assert_eq!(
        game.state.stack[0].entering_object,
        Some(game.object_ref(barred))
    );
    settle(&mut game);
    assert_eq!(game.object_view(aura).attached_to, Some(original_ref));
    assert_eq!(game.object_view(original).controller, controller);
    assert_eq!(game.object_view(barred).controller, opponent);

    let recipient = spawn(&mut game, opponent, hexproof, Zone::Hand);
    cast(&mut game, recipient, None);
    passes(&mut game);
    let exact = game.object_ref(recipient);
    assert_eq!(game.state.stack[0].entering_object, Some(exact));
    assert!(game.state.stack[0].targets.is_empty());
    let checkpoint = game.snapshot();

    let mut departed = game.clone();
    departed.move_object(recipient, Zone::Exile);
    settle(&mut departed);
    assert_eq!(departed.object_view(aura).attached_to, Some(original_ref));
    assert_eq!(departed.object_view(original).controller, controller);

    let mut absent = game.clone();
    absent.move_object(aura, Zone::Exile);
    settle(&mut absent);
    assert_eq!(absent.object_view(recipient).controller, opponent);

    settle(&mut game);
    assert_eq!(game.object_ref(aura), aura_ref);
    assert_eq!(game.object_view(aura).attached_to, Some(exact));
    assert_eq!(game.object_view(recipient).controller, controller);
    assert_eq!(game.object_view(original).controller, opponent);
    let settled = game.snapshot();
    game.restore(&checkpoint).unwrap();
    settle(&mut game);
    assert_eq!(game.snapshot(), settled);
}
