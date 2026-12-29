pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 6),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Blue])),
        &[Instruction::cannot_be_blocked(Subject::Source)],
    )],
    extras: &CardExtras {
        activation_generic_reductions: &[(
            0,
            ActivationGenericReduction::Stat {
                value: StatValue::AtLeast {
                    value: &StatValue::DistinctManaValues(CountFilter::in_your_graveyard(0)),
                    minimum: 5,
                },
                multiplier: 3,
            },
        )],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
