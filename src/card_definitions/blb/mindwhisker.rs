pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: TargetPlan::NONE,
        program: &[Instruction::surveil(1)],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupScaling {
            filters: &[CreatureFilter::OPPONENTS],
            value: StatValue::AtLeast {
                value: &StatValue::GRAVEYARD_CARDS,
                minimum: 7,
            },
            stats: Stats {
                power: -1,
                toughness: 0,
            },
        }],
    }],
    ..CardRules::EMPTY
};
