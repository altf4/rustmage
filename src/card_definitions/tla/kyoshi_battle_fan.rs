// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::JobSelect {
        token: Card::from_catalogue_id(5272),
    }])],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(1, 0)],
    }],
    activated: &[ActivatedAbility::equip(generic(2))],
    ..CardRules::EMPTY
};
