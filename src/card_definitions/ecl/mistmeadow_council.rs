pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::draw(1)])],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(SpellReduction {
            source_only: true,
            filter: CastFilter::Any,
            amount: SpellReductionAmount::Fixed(1),
            turn: CostTurn::Any,
            guard: StepGuard::at_least(
                StatValue::Count(CountFilter {
                    subtype: Some("Kithkin"),
                    ..CountFilter::controlled(0)
                }),
                1,
            ),
        })],
    }],
    ..CardRules::EMPTY
};
