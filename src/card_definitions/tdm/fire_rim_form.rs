pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    triggers: &[TriggeredAbility::enters(&[Instruction::GrantKeywords {
        subject: Subject::Attached,
        keywords: Keywords::FIRST_STRIKE,
    }])],
    keywords: Keywords::FLASH,
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 3,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(2, 0)],
    }],
    ..CardRules::EMPTY
};
