const TAP_CREATURE: ActivatedAbility = ActivatedAbility::battlefield(
    ActivationCost {
        tap: true,
        ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::White]))
    },
    one(TargetRule::CREATURE),
    &[Instruction::Tap(Subject::Targets)],
);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[
        TAP_CREATURE,
        ActivatedAbility {
            guard: ActivationGuard::at_least(StatValue::OpponentPoisonCounters, 3),
            cost: ActivationCost {
                generic: 0,
                ..TAP_CREATURE.cost
            },
            ..TAP_CREATURE
        },
    ],
    ..CardRules::EMPTY
};
