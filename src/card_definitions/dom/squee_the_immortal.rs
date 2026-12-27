pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfGraveyardCastIf(
            StatValue::Fixed(1),
        )],
    }],
    extras: &CardExtras {
        self_exile_cast: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
