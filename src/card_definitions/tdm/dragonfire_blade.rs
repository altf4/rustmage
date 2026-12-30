// Directly authored from the complete pinned Oracle and XMage implementation.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::attachment_stats(2, 2),
        StaticAbilityFragment::AttachmentKeywords(Keywords::HEXPROOF_MONOCOLORED),
    ],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: GROUPS,
    activated: &[ActivatedAbility::equip(generic(4))],
    extras: &CardExtras {
        activation_target_color_discounts: &[(0, 1)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
