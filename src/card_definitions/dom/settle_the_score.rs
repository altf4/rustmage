pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::EXILE,
            Instruction::ChooseControlledPermanentForCounters {
                filter: SacrificeFilter {
                    kinds: PLANESWALKER_KIND as u8,
                    ..SacrificeFilter::ANY
                },
                kind: CounterKind::Loyalty,
                amount: AmountValue::Fixed(2),
            },
        ],
    ),
    ..CardRules::EMPTY
};
