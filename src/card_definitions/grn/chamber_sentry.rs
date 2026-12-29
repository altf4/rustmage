const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::ZERO)
            },
            targets: one(TargetRule::Any),
            program: &[
                Instruction::ActivationXWithSourceCounters {
                    kind: CounterKind::PlusOne,
                },
                Instruction::damage_amount(AmountValue::ChosenX),
            ],
            ..ABILITY
        },
        ActivatedAbility {
            origin: ActivationOrigin::Graveyard,
            cost: ActivationCost::mana(ManaCost::with_symbols(0, &ChoiceColor::ALL)),
            program: &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
            ..ABILITY
        },
    ],
    extras: &CardExtras {
        x_symbols: 1,
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::ColorsSpent,
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
