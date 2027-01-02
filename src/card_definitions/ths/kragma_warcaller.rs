pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            CreatureFilter {
                required_kinds: CREATURE_KIND,
                ..CreatureFilter::YOURS.with_subtype("Minotaur")
            },
            Keywords::HASTE,
        ))],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledSubtypeAttacks {
            subtype: "Minotaur",
            exclude: false,
        },
        &[Instruction::grow(Subject::Event, 2, 0)],
    )],
    ..CardRules::EMPTY
};
