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
            cost: ActivationCost {
                colored: [0, 1, 0, 0, 0, 0],
                generic: 2,
                mana_component: true,
                ..MANA.cost
            },
            program: &[Instruction::TransformSource],
            sorcery: true,
            ..MANA
        },
    ],
    ..CardRules::EMPTY
};
