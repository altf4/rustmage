const LEGENDARY_CREATURES: TargetSpec = TargetSpec::up_to(
    2,
    TargetRule::Filtered {
        base: &TargetRule::in_your_graveyard(CREATURE_KIND),
        predicate: &TargetPredicate::Legendary,
    },
);

const LEGENDARY_DISCOUNT: SpellReduction = SpellReduction {
    source_only: false,
    filter: CastFilter::Legendary,
    amount: SpellReductionAmount::Stat {
        value: StatValue::LinkedExileCardCount,
        factor: 1,
    },
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(LEGENDARY_CREATURES),
        program: &[
            Instruction::ExileTargetsLinkedRememberGreatestManaValue,
            Instruction::DrawAndLoseLife(AmountValue::RememberedCount),
        ],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(LEGENDARY_DISCOUNT)],
    }],
    ..CardRules::EMPTY
};
