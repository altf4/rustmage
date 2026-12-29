// Direct typed behavior from the pinned Oracle and complete XMage sources.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 2,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::attachment_stats(1, 2)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::FLASH,
    static_groups: GROUPS,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[
            Instruction::AttachSource,
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::WITHER,
            },
        ],
    }],
    activated: &[ActivatedAbility::equip(generic(2))],
    ..CardRules::EMPTY
};
