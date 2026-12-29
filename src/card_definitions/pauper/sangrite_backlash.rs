pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(3, -3)],
    }],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(
            0,
            &[ChoiceColor::Red, ChoiceColor::Green],
        )],
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
