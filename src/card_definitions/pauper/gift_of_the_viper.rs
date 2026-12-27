pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::PutCountersMixed {
                subject: Subject::Targets,
                amounts: &[
                    (CounterKind::PlusOne, 1),
                    (CounterKind::Reach, 1),
                    (CounterKind::Deathtouch, 1),
                ],
            },
            Instruction::Untap,
        ],
    ),
    ..CardRules::EMPTY
};
