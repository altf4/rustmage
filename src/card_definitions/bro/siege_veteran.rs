pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                1,
            )],
        },
        TriggeredAbility::on_departure(
            DepartureRule {
                subtypes: &["Soldier"],
                nontoken: true,
                ..DepartureRule::YOUR_OTHER_PERMANENT_DIES
            },
            &[Instruction::create_tokens(Card(6973), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
