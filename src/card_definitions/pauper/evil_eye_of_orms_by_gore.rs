pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 6),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::ControlledAttacksRequireSubtype(
                "Eye",
            )],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::OnlyBlockedByCreaturesOfSubtype(
                "Wall",
            )],
        },
    ],
    ..CardRules::EMPTY
};
