// Actual, unprevented damage recipients receive the independent death replacement.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE_OR_PLANESWALKER),
        &[
            Instruction::IfBargained { skip: 3 },
            Instruction::Damage {
                amount: AmountValue::Fixed(3),
                mode: DamageMode::ExileIfDies(DamageExile::Permanents),
            },
            Instruction::scry(1),
            Instruction::Skip(1),
            Instruction::Damage {
                amount: AmountValue::Fixed(2),
                mode: DamageMode::ExileIfDies(DamageExile::Permanents),
            },
        ],
    ),
    extras: &CardExtras {
        bargain_reduction: Some(0),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
