pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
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
        condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        targets: one(TargetRule::your_permanent(LAND_KIND)),
        program: &[
            Instruction::AnimateEarthbendTargets,
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2),
            Instruction::RegisterEarthbendReturn,
        ],
    }],
    ..CardRules::EMPTY
};
