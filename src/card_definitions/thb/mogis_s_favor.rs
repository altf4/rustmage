const BONUS: Stats = Stats {
    power: 2,
    toughness: -1,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::AttachmentStats(BONUS)],
    }],
    extras: &CardExtras {
        escape_cost: Some((ManaCost::with_symbols(2, &[ChoiceColor::Black]), 2)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
