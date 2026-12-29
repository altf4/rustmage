const ACTIVATE: ActivatedAbility = ActivatedAbility::battlefield(
    ActivationCost::ZERO,
    one(TargetRule::CREATURE),
    &[Instruction::put_counters(
        Subject::Targets,
        CounterKind::PlusOne,
        1,
    )],
);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White]))
            },
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::HasCounter(CounterKind::PlusOne),
            }),
            ..ACTIVATE
        },
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::White; 2]))
            },
            ..ACTIVATE
        },
    ],
    ..CardRules::EMPTY
};
