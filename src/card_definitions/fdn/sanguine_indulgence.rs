// Directly authored from the paired pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(2, TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[Instruction::RETURN_TO_HAND],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(SpellReduction {
            source_only: true,
            filter: CastFilter::Any,
            amount: SpellReductionAmount::Fixed(3),
            turn: CostTurn::Any,
            guard: StepGuard::at_least(StatValue::LifeGainedThisTurn, 3),
        })],
    }],
    ..CardRules::EMPTY
};
