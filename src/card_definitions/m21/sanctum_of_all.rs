const SHRINES: StatValue = StatValue::Count(CountFilter {
    subtype: Some("Shrine"),
    ..CountFilter::controlled(0)
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::may(1),
            Instruction::SearchLibraryAndOrGraveyardToBattlefield(SearchFilter::Subtype("Shrine")),
        ],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AdditionalTriggers {
            scope: AdditionalTriggerScope::OtherControlledSubtype("Shrine"),
            condition: StatValue::AtLeast {
                value: &SHRINES,
                minimum: 6,
            },
        }],
    }],
    ..CardRules::EMPTY
};
