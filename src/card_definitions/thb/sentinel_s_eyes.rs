pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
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
        escape_cost: Some((ManaCost::with_symbols(0, &[ChoiceColor::White]), 2)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
