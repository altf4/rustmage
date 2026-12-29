const REDUCTION: SpellReduction = SpellReduction {
    source_only: true,
    filter: CastFilter::Any,
    amount: SpellReductionAmount::Fixed(2),
    turn: CostTurn::Any,
    guard: StepGuard::Expression {
        value: StatValue::OwnCreatureCardsPutIntoGraveyardThisTurn,
        minimum: Some(1),
        maximum: None,
    },
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(2, TargetRule::in_your_graveyard(1)),
        &[Instruction::RETURN_TO_HAND],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(REDUCTION)],
    }],
    ..CardRules::EMPTY
};
