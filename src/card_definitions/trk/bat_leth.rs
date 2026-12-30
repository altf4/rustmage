// Pinned Oracle and complete XMage class: targeted entry shrink and equip {2}.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::attachment_stats(2, 0)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::grow(Subject::Targets, -2, -2)],
    }],
    activated: &[ActivatedAbility::equip(generic(2))],
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
