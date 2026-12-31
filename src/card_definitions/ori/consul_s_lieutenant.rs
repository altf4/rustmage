pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FIRST_STRIKE,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::RENOWN,
            &[
                Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
                Instruction::BecomeRenowned,
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::exactly(StatValue::SourceRenowned, 1),
                event: &TriggerCondition::SelfAttacks,
            },
            &[Instruction::grow_group(
                BattlefieldGroup::Creatures(&[CreatureFilter {
                    attacking: true,
                    ..CreatureFilter::OTHER_YOURS
                }]),
                1,
                1,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
