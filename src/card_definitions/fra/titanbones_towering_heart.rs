pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::LifeGained {
                first_only: false,
                own_turn: false,
            },
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                2,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfDiscarded,
            &[Instruction::gain_life(3)],
        ),
    ],
    keywords: Keywords::REACH,
    ..CardRules::EMPTY
};
