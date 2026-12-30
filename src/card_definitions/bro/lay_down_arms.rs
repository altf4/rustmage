pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ManaValueAtMost {
            base: &TargetRule::CREATURE,
            amount: AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Plains"),
                ..CountFilter::controlled(LAND_KIND)
            })),
            maximum: None,
        }),
        &[
            Instruction::EXILE,
            Instruction::GainLife(PlayerSet::TargetController, AmountValue::Fixed(3)),
        ],
    ),

    ..CardRules::EMPTY
};
