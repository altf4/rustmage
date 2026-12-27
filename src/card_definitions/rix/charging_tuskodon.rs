const DOUBLE_TRAMPLE: ReplacementSpec = ReplacementSpec::DoubleSelfCombatDamageToPlayer;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::TRAMPLE,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, DOUBLE_TRAMPLE)],
    }],
    extras: &CardExtras {
        replacement_effects: &[DOUBLE_TRAMPLE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
