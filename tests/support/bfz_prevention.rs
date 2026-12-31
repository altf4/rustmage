use rustmage_core::cards::{
    authored::{CardExtras, CardRules, one},
    *,
};

pub(super) const FOCUS: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 2, 2),
            Instruction::PreventColorlessDamageToTargetsThisTurn,
        ],
    ),
    ..CardRules::EMPTY
};

pub(super) const COLORLESS_DAMAGE: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Any), &[Instruction::damage(2)]),
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
