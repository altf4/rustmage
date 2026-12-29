pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::dies(&[Instruction::LoseLife(
        PlayerSet::Opponent,
        AmountValue::Fixed(1),
    )])],
    deck_limit: None,
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(1, 1)],
    }],
    extras: &CardExtras {
        role: Some(RoleKind::Wicked),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
