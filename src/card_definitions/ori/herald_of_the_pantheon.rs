pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(SpellReduction {
            source_only: false,
            filter: CastFilter::Enchantment,
            amount: SpellReductionAmount::Fixed(1),
            turn: CostTurn::Any,
            guard: StepGuard::Always,
        })],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Enchantment,
            ordinal: None,
        },
        &[Instruction::gain_life(1)],
    )],
    ..CardRules::EMPTY
};
