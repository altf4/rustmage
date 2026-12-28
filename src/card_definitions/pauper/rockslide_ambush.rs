pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::DamageScaled(AmountValue::Stat(
            StatValue::Count(CountFilter {
                zone: CountZone::Battlefield,
                relation: 0,
                kind: 2,
                exclude: 0,
                subtype: Some("Mountain"),
                basic: false,
                other: false,
                cards_only: false,
            }),
        ))],
    ),
    ..CardRules::EMPTY
};
