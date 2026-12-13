const fn other(subtype: &'static str) -> CreatureFilter {
    CreatureFilter {
        relation: 0,
        other: true,
        subtype: Some(subtype),
        keyword: Keywords::NONE,
        attacking: false,
        tokens: None,
        artifact: false,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[
                other("Pest"),
                other("Bat"),
                other("Insect"),
                other("Snake"),
                other("Spider"),
            ],
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 4)],
    }],
    ..CardRules::EMPTY
};
