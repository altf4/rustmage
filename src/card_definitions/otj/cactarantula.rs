pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfTargeted {
            relation: CastRelation::Opponent,
            spells_only: false,
        },
        &[Instruction::may(1), Instruction::draw(1)],
    )],
    keywords: Keywords::REACH,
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
                    subtype: Some("Desert"),
                    ..CountFilter::controlled(0)
                }),
                1,
            ),
        })],
    }],
    ..CardRules::EMPTY
};
