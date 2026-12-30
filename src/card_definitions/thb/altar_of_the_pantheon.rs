pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::DevotionIncrease(1)],
    }],
    activated: &[ActivatedAbility::tap(&[
        Instruction::AddMana(ManaProduction::any_color(1)),
        Instruction::GainLifeIfControlsAny {
            amount: 1,
            filters: &[
                ControlledPermanentFilter {
                    subtype: Some("God"),
                    ..ControlledPermanentFilter::ANY
                },
                ControlledPermanentFilter {
                    subtype: Some("Demigod"),
                    ..ControlledPermanentFilter::ANY
                },
                ControlledPermanentFilter {
                    legendary: true,
                    all_kinds: ENCHANTMENT_KIND,
                    ..ControlledPermanentFilter::ANY
                },
            ],
        },
    ])],
    ..CardRules::EMPTY
};
