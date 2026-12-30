pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::damage_amount(AmountValue::Stat(StatValue::Sum(&[
                StatValue::Fixed(2),
                StatValue::Count(CountFilter {
                    subtype: Some("Lesson"),
                    ..CountFilter::in_your_graveyard(0)
                }),
            ]))),
            Instruction::ExileIfDiesThisTurn,
        ],
    ),
    ..CardRules::EMPTY
};
