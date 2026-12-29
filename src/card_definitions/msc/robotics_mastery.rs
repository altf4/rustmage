pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5262),
        2,
    )])],
    keywords: Keywords::FLASH,
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 3,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(2, 2)],
    }],
    ..CardRules::EMPTY
};
