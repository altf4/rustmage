pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Black])),
        &[
            Instruction::IfSubjectSuspected {
                subject: Subject::Source,
                skip: 2,
            },
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            Instruction::Skip(1),
            Instruction::Suspect {
                subject: Subject::Source,
            },
        ],
    )],
    ..CardRules::EMPTY
};
