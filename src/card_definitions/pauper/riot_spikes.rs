pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(2, -1)],
    }],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(0, &[ChoiceColor::Red])],
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
