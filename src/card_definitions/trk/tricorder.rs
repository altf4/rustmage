// Oracle and pinned XMage reviewed.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::attachment_stats(1, 1)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::EquippedAttacks,
        &[Instruction::surveil(1)],
    )],
    activated: &[ActivatedAbility::equip(generic(1))],
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
