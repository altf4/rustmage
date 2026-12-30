pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLYING.union(Keywords::LIFELINK),
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            CreatureFilter {
                subtype: Some("Pegasus"),
                required_kinds: CREATURE_KIND,
                ..CreatureFilter::YOURS
            },
            Keywords::LIFELINK,
        ))],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_ENCHANTMENT_ENTERS,
        &[Instruction::create_tokens(Card(10345), 1)],
    )],
    ..CardRules::EMPTY
};
