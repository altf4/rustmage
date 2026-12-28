pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Object {
        zone: TargetZone::Battlefield,
        kinds: 1,
        relation: -1,
        other: false,
        nonland: false,
        tapped: true,
        min_mana: 0,
        max_mana: u32::MAX,
    })),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttachedUntap(
            UntapRestriction::ControllerStep,
        )],
    }],
    extras: &CardExtras {
        enchant_restriction: Some(EnchantRestriction::Tapped),
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
