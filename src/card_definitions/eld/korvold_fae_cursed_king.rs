pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfEntersOrAttacks,
            &[Instruction::sacrifice(
                PlayerSet::Controller,
                SacrificeFilter {
                    other: true,
                    ..SacrificeFilter::ANY
                },
                1,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Sacrificed {
                filter: SacrificeFilter::ANY,
                own_turn: false,
            },
            &[
                Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
                Instruction::draw(1),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
