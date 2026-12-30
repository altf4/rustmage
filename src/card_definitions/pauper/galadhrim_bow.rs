pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[
            Instruction::AttachSource,
            Instruction::Untap(Subject::Targets),
        ],
    }],
    activated: &[ActivatedAbility::equip(generic(2))],
    keywords: Keywords::FLASH,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(1, 2),
            StaticAbilityFragment::AttachmentKeywords(Keywords::REACH),
        ],
    }],

    ..CardRules::EMPTY
};
