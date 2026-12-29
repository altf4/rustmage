pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[
                CreatureFilter::OTHER_YOURS.with_subtype("Pest"),
                CreatureFilter::OTHER_YOURS.with_subtype("Bat"),
                CreatureFilter::OTHER_YOURS.with_subtype("Insect"),
                CreatureFilter::OTHER_YOURS.with_subtype("Snake"),
                CreatureFilter::OTHER_YOURS.with_subtype("Spider"),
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
        program: &[Instruction::gain_life(4)],
    }],
    ..CardRules::EMPTY
};
