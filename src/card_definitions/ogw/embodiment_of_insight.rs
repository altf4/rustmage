pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::VIGILANCE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            CreatureFilter {
                required_kinds: LAND_KIND,
                ..CreatureFilter::YOURS
            },
            Keywords::VIGILANCE,
        ))],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LANDFALL,
        targets: one(TargetRule::your_permanent(LAND_KIND)),
        program: &[
            Instruction::may(1),
            Instruction::animate(
                Subject::Targets,
                &AnimationSpec {
                    creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
                    base: Some((3, 3)),
                    keywords: Keywords::HASTE,
                    ..AnimationSpec::UNTIL_END_OF_TURN
                },
            ),
        ],
    }],
    ..CardRules::EMPTY
};
