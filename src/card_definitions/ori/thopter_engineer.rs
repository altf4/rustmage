pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5266),
        1,
    )])],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            CreatureFilter {
                required_kinds: ARTIFACT_KIND,
                ..CreatureFilter::YOURS
            },
            Keywords::HASTE,
        ))],
    }],
    ..CardRules::EMPTY
};
