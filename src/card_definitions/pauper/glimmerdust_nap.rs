pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Object(ObjectTarget {
        kinds: CREATURE_KIND,
        tapped: true,
        ..ObjectTarget::ANY
    }))),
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
