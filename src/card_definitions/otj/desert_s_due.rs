const DESERTS: StatValue = StatValue::Count(CountFilter {
    subtype: Some("Desert"),
    ..CountFilter::controlled(0)
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::Grow {
            subject: Subject::Targets,
            amount: AmountValue::Stat(StatValue::Sum(&[StatValue::Fixed(2), DESERTS])),
            power: -1,
            toughness: -1,
        }],
    ),
    ..CardRules::EMPTY
};
