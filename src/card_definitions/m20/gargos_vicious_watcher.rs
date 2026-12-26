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
        fragments: &[StaticAbilityFragment::CostReduction(0, HYDRA_DISCOUNT)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledCreatureTargetedBySpell,
        targets: TargetPlan::Single(TargetSpec {
            rule: TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: 1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            min: 0,
            max: 1,
        }),
        program: &[Instruction::FightSource],
    }],
    extras: &CardExtras {
        cost_reductions: &[HYDRA_DISCOUNT],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
