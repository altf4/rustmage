pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::CANT_BLOCK,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Black; 2])),
            &[Instruction::ReturnSource(
                ReturnSpec::YOUR_CONTROL.with_counter(CounterKind::PlusOne, 1),
            )],
        )
    }],
    extras: &CardExtras {
        activation_generic_reductions: &[(
            0,
            ActivationGenericReduction::Stat {
                value: StatValue::AtLeast {
                    value: &StatValue::NonbasicLands(CastRelation::Opponent),
                    minimum: 4,
                },
                multiplier: 4,
            },
        )],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
