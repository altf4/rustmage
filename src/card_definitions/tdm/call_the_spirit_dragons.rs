const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
        CreatureFilter {
            subtype: Some("Dragon"),
            ..CreatureFilter::YOURS
        },
        Keywords::INDESTRUCTIBLE,
    ))],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: GROUPS,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: TargetPlan::NONE,
        program: &[Instruction::PutColorCountersAndWin { subtype: "Dragon" }],
    }],
    ..CardRules::EMPTY
};
