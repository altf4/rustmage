const SIZE: StatExpr = StatExpr {
    value: StatValue::HighestLifeTotal,
    multiplier: -1,
    offset: 20,
};
const STATS: DynamicStats = DynamicStats {
    power: Some(SIZE),
    toughness: Some(SIZE),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(0, STATS)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCastKicked,
        targets: TargetPlan::NONE,
        program: &[Instruction::LoseHalfLifeRoundedUp(PlayerSet::Each)],
    }],
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            colored: [0, 0, 1, 0, 0, 0],
            generic: 4,
        }),
        dynamic_stats: Some(STATS),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
