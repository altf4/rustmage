pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::DamageScaled(AmountValue::Stat(StatValue::Count(CountFilter {
                zone: CountZone::Battlefield,
                relation: -1,
                kind: 0,
                exclude: 0,
                subtype: Some("Cleric"),
                basic: false,
                other: false,
                cards_only: false,
            }))),
            Instruction::GainLifeScaled(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::Count(CountFilter {
                    zone: CountZone::Battlefield,
                    relation: -1,
                    kind: 0,
                    exclude: 0,
                    subtype: Some("Cleric"),
                    basic: false,
                    other: false,
                    cards_only: false,
                })),
            ),
        ],
    ),
    ..CardRules::EMPTY
};
