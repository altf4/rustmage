pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::EndTurn]),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(SpellReduction {
            source_only: true,
            filter: CastFilter::Any,
            turn: CostTurn::Own,
            guard: StepGuard::Always,
            amount: SpellReductionAmount::Mana(ManaCost::with_symbols(2, &[ChoiceColor::Blue; 2])),
        })],
    }],
    ..CardRules::EMPTY
};
