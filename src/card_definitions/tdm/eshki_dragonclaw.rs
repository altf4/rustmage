// Directly authored from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::VIGILANCE.union(Keywords::TRAMPLE),
    triggers: &[
        TriggeredAbility::ward::<1>(),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::at_least(
                    StatValue::Sum(&[
                        StatValue::AtLeast {
                            value: &StatValue::CreatureSpellsCastThisTurn,
                            minimum: 1,
                        },
                        StatValue::AtLeast {
                            value: &StatValue::NoncreatureSpellsCastThisTurn,
                            minimum: 1,
                        },
                    ]),
                    2,
                ),
                event: &TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            },
            &[
                Instruction::draw(1),
                Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 2),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
