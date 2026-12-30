// Oracle and pinned XMage KiraNerysFirebrand: controlled creatures enter as attackers.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::TRAMPLE,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledCreatureEntryTappedAttacking],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_OTHER_CREATURE_ENTERS,
        &[Instruction::grow(Subject::Entering, 1, 1)],
    )],
    ..CardRules::EMPTY
};
