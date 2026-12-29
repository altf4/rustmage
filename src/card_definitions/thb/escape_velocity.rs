pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(1, 0),
            StaticAbilityFragment::AttachmentKeywords(Keywords::HASTE),
        ],
    }],
    extras: &CardExtras {
        escape_cost: Some((
            ManaCost {
                generic: 1,
                colored: [0, 0, 0, 1, 0, 0],
            },
            2,
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
