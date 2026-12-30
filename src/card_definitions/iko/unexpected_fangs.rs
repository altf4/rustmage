pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::PutCountersMixed {
            subject: Subject::Targets,
            amounts: &[(CounterKind::PlusOne, 1), (CounterKind::Lifelink, 1)],
        }],
    ),
    ..CardRules::EMPTY
};
