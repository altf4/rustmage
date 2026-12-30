pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5318),
        2,
    )])],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            CreatureFilter {
                attacking: true,
                tokens: Some(true),
                ..CreatureFilter::YOURS
            },
            Keywords::FIRST_STRIKE,
        ))],
    }],
    ..CardRules::EMPTY
};
