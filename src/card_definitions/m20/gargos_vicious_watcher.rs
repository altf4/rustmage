const HYDRA_DISCOUNT: SpellReduction = SpellReduction {
    source_only: false,
    filter: CastFilter::Subtype("Hydra"),
    amount: SpellReductionAmount::Fixed(4),
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(8, 7),
    keywords: Keywords::VIGILANCE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(HYDRA_DISCOUNT)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledCreatureTargetedBySpell,
        targets: TargetPlan::up_to(1, TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::FightSource],
    }],
    ..CardRules::EMPTY
};
