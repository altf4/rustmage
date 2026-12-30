// Direct typed behavior from complete Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentKeywords(
            Keywords::DOUBLE_STRIKE,
        )],
    }],
    activated: &[
        ActivatedAbility::equip(generic(4)),
        ActivatedAbility::crew::<2>(),
    ],
    keywords: Keywords::DOUBLE_STRIKE,
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 2,
            toughness: 2,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
