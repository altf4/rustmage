pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Sacrificed {
            filter: SacrificeFilter {
                other: true,
                ..SacrificeFilter::ANY
            },
            own_turn: false,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::grow(Subject::Source, 1, 0)],
    }],
    ..CardRules::EMPTY
};
