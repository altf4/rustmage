// Direct typed back face from the paired Oracle and XMage sources.
const MANA: ActivatedAbility = ActivatedAbility::tap(&[
    Instruction::AddMana(ManaProduction::colored(ChoiceColor::Blue, 1)),
    Instruction::RemoveSourceCounterIfAny {
        kind: CounterKind::Time,
        skip: 0,
    },
]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        MANA,
        ActivatedAbility {
            guard: ActivationGuard::SourceCounterExactly {
                kind: CounterKind::Time,
                amount: 0,
            },
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana_and_tap(ManaCost::with_symbols(2, &[ChoiceColor::Blue])),
                &[Instruction::TransformSource],
            )
        },
    ],
    ..CardRules::EMPTY
};
