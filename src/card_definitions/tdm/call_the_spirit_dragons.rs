const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
        CreatureFilter::YOURS.with_subtype("Dragon"),
        Keywords::INDESTRUCTIBLE,
    ))],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: GROUPS,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::PutColorCountersAndWin { subtype: "Dragon" }],
    )],
    ..CardRules::EMPTY
};
