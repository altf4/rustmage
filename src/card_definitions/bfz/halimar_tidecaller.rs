pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::in_your_graveyard(0),
            predicate: &TargetPredicate::HasAwaken,
        }),
        program: &[Instruction::may(1), Instruction::RETURN_TO_HAND],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            CreatureFilter {
                required_kinds: LAND_KIND,
                ..CreatureFilter::YOURS
            },
            Keywords::FLYING,
        ))],
    }],
    ..CardRules::EMPTY
};
