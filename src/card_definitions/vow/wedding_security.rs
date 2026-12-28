pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::may_sacrifice(
                SacrificeFilter {
                    subtype: Some("Blood"),
                    tokens: Some(true),
                    ..SacrificeFilter::ANY
                },
                2,
            ),
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            Instruction::draw(1),
        ],
    }],
    ..CardRules::EMPTY
};
