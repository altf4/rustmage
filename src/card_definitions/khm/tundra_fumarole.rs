pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE_OR_PLANESWALKER),
        &[
            Instruction::damage(4),
            Instruction::AddRetainedManaScaled {
                color: 5,
                amount: AmountValue::SnowManaSpent,
                retention: ManaRetention::Turn,
            },
        ],
    ),
    extras: &CardExtras {
        snow: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
