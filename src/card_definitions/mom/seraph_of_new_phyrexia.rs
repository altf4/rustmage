pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::may_sacrifice(
                SacrificeFilter {
                    kinds: CREATURE_KIND | ARTIFACT_KIND,
                    ..SacrificeFilter::OTHER_CREATURE
                },
                1,
            ),
            Instruction::grow(Subject::Source, 2, 1),
        ],
    }],
    ..CardRules::EMPTY
};
