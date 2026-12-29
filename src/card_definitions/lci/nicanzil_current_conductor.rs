pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::CreatureExploresCardYou { land: true },
            &[Instruction::MayPutHandLand {
                tapped: true,
                skip: 0,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::CreatureExploresCardYou { land: false },
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
