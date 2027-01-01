pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 4),
    keywords: Keywords::INDESTRUCTIBLE,
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Type,
            fragments: &[StaticAbilityFragment::SourceNoncreatureBelowDevotion {
                colors: colors::WHITE | colors::RED,
                minimum: 7,
            }],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(
                KeywordGrant::controlled(CREATURE_KIND, false, Keywords::MENACE),
            )],
        },
        StaticAbilityGroup {
            line: 3,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(
                0,
                ReplacementSpec::PreventDamageToControlledAttackers,
            )],
        },
    ],
    ..CardRules::EMPTY
};
