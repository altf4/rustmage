pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            CreatureFilter::YOURS.with_subtype("Thopter"),
            Keywords::HASTE,
        ))],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CastFromExile(&TriggerCondition::SpellCastOrLandPlayed),
        &[Instruction::create_tokens(Card(5266), 1)],
    )],
    ..CardRules::EMPTY
};
