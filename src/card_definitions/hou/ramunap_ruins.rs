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
                ChoiceColor::Red,
                1,
            ))],
        ),
        ActivatedAbility {
            sorcery: false,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                        subtype: Some("Desert"),
                        ..SacrificeFilter::ANY
                    })),
                    ..ActivationCost::mana_and_tap(ManaCost::with_symbols(
                        2,
                        &[ChoiceColor::Red; 2],
                    ))
                },
                &[Instruction::damage_players(PlayerSet::Opponent, 2)],
            )
        },
    ],
    ..CardRules::EMPTY
};
