pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GainLifeScaled(
            PlayerSet::Controller,
            AmountValue::Stat(StatValue::Count(CountFilter {
                zone: CountZone::Battlefield,
                relation: -1,
                kind: 2,
                exclude: 0,
                subtype: Some("Forest"),
                basic: false,
                other: false,
                cards_only: false,
            })),
        )],
    ),
    ..CardRules::EMPTY
};
