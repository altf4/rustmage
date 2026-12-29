// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[Instruction::Damage {
            amount: AmountValue::ChosenX,
            mode: DamageMode::UnpreventableAtX(5),
        }],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        uncounterable_x_minimum: Some(5),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
