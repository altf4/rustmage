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
                ChoiceColor::Black,
                1,
            ))],
        ),
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost {
                    additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                        subtype: Some("Desert"),
                        ..SacrificeFilter::ANY
                    })),
                    ..ActivationCost::mana_and_tap(ManaCost::with_symbols(
                        2,
                        &[ChoiceColor::Black; 2],
                    ))
                },
                one(TargetRule::OPPOSING_CREATURE),
                &[Instruction::put_counters(
                    Subject::Targets,
                    CounterKind::MinusOne,
                    2,
                )],
            )
        },
    ],
    ..CardRules::EMPTY
};
