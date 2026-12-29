// Typed rules from the pinned Oracle and XMage sources.
const DISCOUNT: SpellReduction = SpellReduction {
    source_only: false,
    filter: CastFilter::Planeswalker,
    amount: SpellReductionAmount::Fixed(1),
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::PutControlledPermanentCounterBatch(&[(
            ControlledPermanentFilter {
                all_kinds: CREATURE_KIND,
                ..ControlledPermanentFilter::ANY
            },
            CounterKind::PlusOne,
            1,
        )])],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(DISCOUNT)],
    }],
    ..CardRules::EMPTY
};
