pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokensScaledRememberEntrants {
                token: Card::from_catalogue_id(5347),
                amount: AmountValue::Fixed(1),
                tapped: false,
            },
            Instruction::PutRememberedPermanentCountersScaled {
                kind: CounterKind::PlusOne,
                amount: AmountValue::Stat(StatValue::CONTROLLER_LANDS),
            },
        ],
    ),
    ..CardRules::EMPTY
};
