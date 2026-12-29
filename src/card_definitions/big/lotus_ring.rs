// Complete Oracle body authored from the paired pinned XMage source.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::INDESTRUCTIBLE,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::AttachmentKeywords(Keywords::VIGILANCE),
                StaticAbilityFragment::AttachmentMana {
                    kinds: CREATURE_KIND,
                    sacrifice: true,
                    production: ManaProduction::any_color(3),
                },
            ],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::attachment_stats(3, 3)],
        },
    ],
    activated: &[ActivatedAbility::equip(generic(3))],
    ..CardRules::EMPTY
};
