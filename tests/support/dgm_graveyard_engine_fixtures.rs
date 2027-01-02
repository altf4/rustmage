//! Shared by the Dragon's Maze graveyard scenarios and decision fork audit.
use rustmage_core::{cards::authored::CardRules, cards::*};

pub(super) const SHAMAN: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    activated: &[ActivatedAbility::bloodrush(
        ManaCost::with_symbols(1, &[ChoiceColor::Red]),
        &[Instruction::grow(Subject::Targets, 3, 1)],
    )],
    triggers: &[TriggeredAbility::graveyard_combat_damage(&[
        Instruction::may_pay_generic::<3>(1),
        Instruction::ReturnSourceToHand(TargetZone::Graveyard),
    ])],
    ..CardRules::EMPTY
};

pub(super) const PROVIDER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::GRANTED_SCAVENGE],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::GraveyardCreatureScavenge(0)],
    }],
    ..CardRules::EMPTY
};

pub(super) const SKELETON: CardRules = CardRules {
    effect: Effect::Creature(4, 1),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::mill(4)),
                ..ActivationCost::mana(ManaCost::with_symbols(
                    2,
                    &[ChoiceColor::Black, ChoiceColor::Green],
                ))
            },
            &[Instruction::ReturnSource(ReturnSpec::OWNER)],
        )
    }],
    ..CardRules::EMPTY
};
