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
        program: &[Instruction::CounterUnlessPay {
            cost: generic(2),
            subject: CounterSubject::Related,
            exile: false,
            unpaid_skip: 0,
        }],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(0, DISCOUNT)],
    }],
    extras: &CardExtras {
        cost_reductions: &[DISCOUNT],
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
