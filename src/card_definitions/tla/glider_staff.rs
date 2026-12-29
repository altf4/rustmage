// Direct typed behavior from the pinned Oracle and XMage sources.
const ATTACHMENT: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::attachment_stats(1, 1),
        StaticAbilityFragment::AttachmentKeywords(Keywords::FLYING),
    ],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(1, TargetRule::CREATURE),
        program: &[Instruction::AirbendTargets],
    }],
    activated: &[ActivatedAbility::equip(generic(2))],
    static_groups: ATTACHMENT,
    ..CardRules::EMPTY
};
