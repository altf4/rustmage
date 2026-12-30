pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::MENACE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CantGainLife],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Enters {
            relation: CastRelation::Any,
            other: true,
            predicate: EntryPredicate::kinds(CREATURE_KIND),
        },
        &[Instruction::damage_players(
            PlayerSet::EventObjectController,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
