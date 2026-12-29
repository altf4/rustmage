const DISCOUNT: SpellReduction = SpellReduction {
    filter: CastFilter::Any,
    turn: CostTurn::Any,
    source_only: true,
    guard: StepGuard::CreatureDied,
    amount: SpellReductionAmount::Fixed(2),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(8, 7),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Ward,
        targets: TargetPlan::NONE,
        program: &[Instruction::counter_unless_pay(CounterSubject::Related, 2)],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(DISCOUNT)],
    }],

    ..CardRules::EMPTY
};
