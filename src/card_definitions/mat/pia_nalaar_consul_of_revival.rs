pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            CreatureFilter {
                subtype: Some("Thopter"),
                ..CreatureFilter::YOURS
            },
            Keywords::HASTE,
        ))],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CastFromExile(&TriggerCondition::SpellCastOrLandPlayed),
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card(5266), 1)],
    }],
    ..CardRules::EMPTY
};
