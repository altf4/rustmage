pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    keywords: Keywords::FLYING.union(Keywords::HASTE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            CreatureFilter::OTHER_YOURS,
            Keywords::HASTE,
        ))],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OpponentCastsMatchingOwnGraveyardName {
            kinds: CREATURE_KIND | PLANESWALKER_KIND,
        },
        &[Instruction::LoseLife(
            PlayerSet::CastingPlayer,
            AmountValue::Fixed(10),
        )],
    )],
    ..CardRules::EMPTY
};
