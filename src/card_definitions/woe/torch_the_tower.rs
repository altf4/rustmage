// Actual, unprevented damage recipients receive the independent death replacement.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE_OR_PLANESWALKER),
        &[
            Instruction::ExileDamagedIfDiesThisTurn,
            Instruction::IfBargained { skip: 3 },
            Instruction::damage(3),
            Instruction::scry(1),
            Instruction::Skip(1),
            Instruction::damage(2),
        ],
    ),
    extras: &CardExtras {
        bargain_reduction: Some(0),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
