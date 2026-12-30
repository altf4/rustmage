// Complete printed obligations from pinned Oracle and XMage sources.
const BONUS: ScalingModifier = ScalingModifier::source(StatValue::HasEnduringStory, 1, 0);
const GROUPS: &[StaticAbilityGroup] = &[
    StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Storied],
    },
    StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::VIGILANCE).when(StatValue::HasEnduringStory),
            ),
            StaticAbilityFragment::ScalingModifier(BONUS),
        ],
    },
];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
