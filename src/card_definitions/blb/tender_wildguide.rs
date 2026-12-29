// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfOffspring,
        &[Instruction::CreateCopyTokenWithExceptions {
            subject: Subject::Source,
            amount: 1,
            exceptions: CopyExceptions {
                base: Some((1, 1)),
                ..CopyExceptions::NONE
            },
        }],
    )],
    activated: &[
        ActivatedAbility::TAP_ANY_COLOR,
        ActivatedAbility::tap(&[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            1,
        )]),
    ],
    extras: &CardExtras {
        offspring_cost: Some(generic(2)),
        offspring_copy: Some(Card(5283)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
