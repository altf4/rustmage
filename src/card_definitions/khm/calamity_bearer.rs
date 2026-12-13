const GIANT_DAMAGE: ReplacementSpec = ReplacementSpec::DoubleControlledSubtypeDamage("Giant");

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, GIANT_DAMAGE)],
    }],
    extras: &CardExtras {
        replacement_effects: &[GIANT_DAMAGE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
