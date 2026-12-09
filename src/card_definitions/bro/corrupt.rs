pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::DamageRememberPlayersScaled(AmountValue::Stat(StatValue::Count(
                CountFilter {
                    zone: CountZone::Battlefield,
                    relation: 0,
                    kind: 2,
                    exclude: 0,
                    subtype: Some("Swamp"),
                    basic: false,
                    other: false,
                    cards_only: false,
                },
            ))),
            Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::DamageDealtThisWay),
        ],
    ),

    ..CardRules::EMPTY
};
