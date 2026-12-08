const DRAGON_DISCOUNT: SpellReduction = SpellReduction {
    source_only: false,
    filter: CastFilter::Subtype("Dragon"),
    amount: SpellReductionAmount::Fixed(1),
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(0, DRAGON_DISCOUNT)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SubtypeEntersYou("Dragon"),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayIfSourceOnBattlefield { skip: 1 },
            Instruction::CopyEnteringOnSourceUntilEndKeepingName,
        ],
    }],
    extras: &CardExtras {
        cost_reductions: &[DRAGON_DISCOUNT],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
