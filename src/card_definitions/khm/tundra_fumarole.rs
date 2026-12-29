pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | PLANESWALKER_KIND)),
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
