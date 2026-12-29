const fn reduction(kinds: u16) -> SpellReduction {
    SpellReduction {
        source_only: true,
        filter: CastFilter::Any,
        amount: SpellReductionAmount::Fixed(1),
        turn: CostTurn::Any,
        guard: StepGuard::at_least(StatValue::ControlsEachPermanentType(kinds), 1),
    }
}
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE_OR_PLANESWALKER),
        &[Instruction::DESTROY],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::CostReduction(reduction(ARTIFACT_KIND)),
            StaticAbilityFragment::CostReduction(reduction(ENCHANTMENT_KIND)),
        ],
    }],
    ..CardRules::EMPTY
};
