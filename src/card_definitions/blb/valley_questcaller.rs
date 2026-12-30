pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::FilteredEntersBatchYou {
            predicate: EntryPredicate::subtypes(&["Rabbit", "Bat", "Bird", "Mouse"]),
            other: true,
        },
        &[Instruction::scry(1)],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[
                CreatureFilter::OTHER_YOURS.with_subtype("Rabbit"),
                CreatureFilter::OTHER_YOURS.with_subtype("Bat"),
                CreatureFilter::OTHER_YOURS.with_subtype("Bird"),
                CreatureFilter::OTHER_YOURS.with_subtype("Mouse"),
            ],
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    }],
    ..CardRules::EMPTY
};
