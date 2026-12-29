const SCRY: ActivatedAbility = ActivatedAbility::untargeted(
    ActivationCost {
        tap: true,
        ..ActivationCost::mana(generic(2))
    },
    &[Instruction::scry(1)],
);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Brick, 3)],
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                remove: Some((Some(CounterKind::Brick), 1)),
                ..SCRY.cost
            },
            program: &[Instruction::draw(1)],
            ..SCRY
        },
        SCRY,
    ],
    ..CardRules::EMPTY
};
