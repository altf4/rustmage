pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Spell {
            controller: CastRelation::Any,
            kinds: 0,
            excluded: 1,
        }),
        &[Instruction::CounterUnlessPayScaled {
            amount: AmountValue::Sum(&[
                AmountValue::Fixed(1),
                AmountValue::Stat(StatValue::PartySize),
            ]),
            exile: false,
        }],
    ),
    ..CardRules::EMPTY
};
