const REDUCTION: SpellReduction = SpellReduction {
    source_only: false,
    filter: CastFilter::CreaturePowerAtLeast(4),
    amount: SpellReductionAmount::Fixed(2),
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    extras: &CardExtras {
        cost_reductions: &[REDUCTION],
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(0, REDUCTION)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::BoostControlledCreaturesByPower {
            power: CreaturePowerQualification::AtLeast(4),
            stats: Stats {
                power: 1,
                toughness: 1,
            },
            keywords: Keywords::TRAMPLE,
        }],
    }],
    ..CardRules::EMPTY
};
