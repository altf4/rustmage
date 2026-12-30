pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::damage_amount(AmountValue::Stat(
            StatValue::Sum(&[
                StatValue::Count(CountFilter::controlled(CREATURE_KIND)),
                StatValue::Count(CountFilter {
                    subtype: Some("Equipment"),
                    ..CountFilter::controlled(0)
                }),
            ]),
        ))],
    ),
    ..CardRules::EMPTY
};
