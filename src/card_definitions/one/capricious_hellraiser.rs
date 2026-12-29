const REDUCTION: SpellReduction = SpellReduction {
    source_only: true,
    filter: CastFilter::Any,
    amount: SpellReductionAmount::Fixed(3),
    turn: CostTurn::Any,
    guard: StepGuard::Expression {
        value: StatValue::GRAVEYARD_CARDS,
        minimum: Some(9),
        maximum: None,
    },
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(REDUCTION)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExileRandomGraveyardRemember(3),
            Instruction::CopyRememberedExileCastFree {
                excluded_kinds: 1 | 2,
            },
        ],
    }],
    ..CardRules::EMPTY
};
