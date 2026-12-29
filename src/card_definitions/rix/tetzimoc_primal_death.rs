pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::DEATHTOUCH,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::OwnTurn,
        origin: ActivationOrigin::Hand,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Black])),
            one(TargetRule::CREATURE),
            &[
                Instruction::RevealHandSourceCost,
                Instruction::put_counters(Subject::Targets, CounterKind::Prey, 1),
            ],
        )
    }],
    triggers: &[TriggeredAbility::enters(&[
        Instruction::DestroyOpposingCreaturesWithCounter(CounterKind::Prey),
    ])],
    ..CardRules::EMPTY
};
