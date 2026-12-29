pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::OncePerIncarnation(&ActivationGuard::THRESHOLD),
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Blue])),
            &[
                Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
                Instruction::draw(1),
            ],
        )
    }],
    ..CardRules::EMPTY
};
