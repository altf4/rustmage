pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),

    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::may(2),
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 3),
            Instruction::Skip(1),
            Instruction::create_tokens(Card::from_catalogue_id(5487), 3),
        ]),
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                kinds: ARTIFACT_KIND,
                ..DepartureRule::YOUR_PERMANENT_DIES
            }),
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::LoseLife(
                PlayerSet::Targeted,
                AmountValue::SourcePower,
            )],
        },
    ],
    ..CardRules::EMPTY
};
