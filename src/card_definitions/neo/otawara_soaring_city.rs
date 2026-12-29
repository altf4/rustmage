pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::TAP_BLUE,
        ActivatedAbility {
            origin: ActivationOrigin::Hand,
            ..ActivatedAbility::battlefield(
                ActivationCost {
                    discard: true,
                    ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Blue]))
                },
                one(object(PERMANENT_KINDS & !(2 | BATTLE_KIND))),
                &[Instruction::RETURN_TO_HAND],
            )
        },
    ],
    extras: &CardExtras {
        activation_generic_reductions: &[(
            1,
            ActivationGenericReduction::Stat {
                value: StatValue::LegendaryCreaturesYouControl,
                multiplier: 1,
            },
        )],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
