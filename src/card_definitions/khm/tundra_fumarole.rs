pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(65)),
        &[
            Instruction::Damage(4),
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
