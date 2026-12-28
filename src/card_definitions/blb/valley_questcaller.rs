pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::FilteredEntersBatchYou {
            predicate: EntryPredicate::SubtypeAny(&["Rabbit", "Bat", "Bird", "Mouse"]),
            other: true,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Scry(1)],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[
                CreatureFilter {
                    subtype: Some("Rabbit"),
                    ..CreatureFilter::OTHER_YOURS
                },
                CreatureFilter {
                    subtype: Some("Bat"),
                    ..CreatureFilter::OTHER_YOURS
                },
                CreatureFilter {
                    subtype: Some("Bird"),
                    ..CreatureFilter::OTHER_YOURS
                },
                CreatureFilter {
                    subtype: Some("Mouse"),
                    ..CreatureFilter::OTHER_YOURS
                },
            ],
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    }],
    ..CardRules::EMPTY
};
