pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost {
                life: 1,
                ..ActivationCost::TAP
            },
            &[Instruction::AddMana(ManaProduction::colored(
                ChoiceColor::White,
                1,
            ))],
        ),
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                        subtype: Some("Desert"),
                        ..SacrificeFilter::ANY
                    })),
                    ..ActivationCost::mana_and_tap(ManaCost::with_symbols(
                        2,
                        &[ChoiceColor::White; 2],
                    ))
                },
                &[Instruction::grow_group(
                    BattlefieldGroup::YOUR_CREATURES,
                    1,
                    1,
                )],
            )
        },
    ],
    ..CardRules::EMPTY
};
