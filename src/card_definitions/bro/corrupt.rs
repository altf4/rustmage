pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::Damage {
                amount: AmountValue::Stat(StatValue::Count(CountFilter {
                    subtype: Some("Swamp"),
                    ..CountFilter::controlled(LAND_KIND)
                })),
                mode: DamageMode::Record(DamageRecord::Players),
            },
            Instruction::GainLife(PlayerSet::Controller, AmountValue::DamageDealtThisWay),
        ],
    ),

    ..CardRules::EMPTY
};
