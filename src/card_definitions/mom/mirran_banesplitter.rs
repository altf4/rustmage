// Directly authored from the pinned Oracle and XMage implementation.
const ATTACHMENT: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 2,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::attachment_stats(2, 0)],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::AttachSource],
    }],
    activated: &[ActivatedAbility::equip(generic(3))],
    static_groups: ATTACHMENT,
    ..CardRules::EMPTY
};
