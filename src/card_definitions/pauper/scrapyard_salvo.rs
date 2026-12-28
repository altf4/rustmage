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
                zone: CountZone::Graveyard,
                relation: 0,
                kind: 16,
                exclude: 0,
                subtype: None,
                basic: false,
                other: false,
                cards_only: true,
            }),
        ))],
    ),
    ..CardRules::EMPTY
};
