// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[
        TriggeredAbility::OFFSPRING_COPY,
        TriggeredAbility::enters(&[
            Instruction::Forage { skip: 1 },
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 2),
        ]),
    ],
    extras: &CardExtras {
        offspring_cost: Some(generic(2)),
        offspring_copy: Some(Card(5253)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
