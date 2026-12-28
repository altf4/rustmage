pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(1, 1),
            StaticAbilityFragment::AttachmentKeywords(Keywords::VIGILANCE),
        ],
    }],
    extras: &CardExtras {
        escape_cost: Some((
            ManaCost {
                generic: 0,
                colored: [1, 0, 0, 0, 0, 0],
            },
            2,
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
