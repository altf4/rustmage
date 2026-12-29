const REDUCTION: SpellReduction = SpellReduction {
    source_only: true,
    filter: CastFilter::Any,
    turn: CostTurn::Any,
    guard: StepGuard::Always,
    amount: SpellReductionAmount::CreaturePower {
        filter: CreatureFilter::YOURS,
        greatest: false,
    },
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(2, object(1 | PLANESWALKER_KIND)),
        &[Instruction::DamageAllTargetsScaled(AmountValue::Fixed(6))],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(REDUCTION)],
    }],
    ..CardRules::EMPTY
};
