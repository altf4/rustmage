pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::damage_amount(AmountValue::Sum(&[
            AmountValue::Stat(StatValue::Count(CountFilter::controlled(CREATURE_KIND))),
            AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Food"),
                ..CountFilter::controlled(0)
            })),
        ]))],
    ),
    ..CardRules::EMPTY
};
