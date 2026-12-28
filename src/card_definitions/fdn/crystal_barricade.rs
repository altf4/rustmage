// Direct typed behavior from complete paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    keywords: Keywords::DEFENDER,
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::PlayerHexproof],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(
                0,
                ReplacementSpec::PreventOtherCreatureNoncombatDamage,
            )],
        },
    ],

    extras: &CardExtras {
        replacement_effects: &[ReplacementSpec::PreventOtherCreatureNoncombatDamage],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
