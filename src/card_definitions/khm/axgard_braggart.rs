pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Boast,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::White])),
            &[
                Instruction::Untap(Subject::Source),
                Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            ],
        )
    }],
    ..CardRules::EMPTY
};
