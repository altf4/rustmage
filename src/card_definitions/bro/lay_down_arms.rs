pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ManaValueAtMost {
            base: &TargetRule::CREATURE,
            amount: AmountValue::Stat(StatValue::Count(CountFilter {
                zone: CountZone::Battlefield,
                relation: 0,
                kind: 2,
                exclude: 0,
                subtype: Some("Plains"),
                basic: false,
                other: false,
                cards_only: false,
            })),
            maximum: None,
        }),
        &[
            Instruction::Exile,
            Instruction::GainLife(PlayerSet::TargetController, AmountValue::Fixed(3)),
        ],
    ),

    ..CardRules::EMPTY
};
