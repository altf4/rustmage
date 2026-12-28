pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::Player {
                opponent_only: false,
            },
            object(64),
        ])),
        &[Instruction::DamageScaled(AmountValue::Stat(
            StatValue::Count(CountFilter {
                zone: CountZone::Battlefield,
                relation: 0,
                kind: 0,
                exclude: 0,
                subtype: Some("Goblin"),
                basic: false,
                other: false,
                cards_only: false,
            }),
        ))],
    ),
    ..CardRules::EMPTY
};
