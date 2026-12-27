const CAP: ReplacementSpec = ReplacementSpec::CapDamageToOtherControlledSubtype {
    subtype: "Dinosaur",
    maximum: 1,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, CAP)],
    }],
    extras: &CardExtras {
        replacement_effects: &[CAP],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
