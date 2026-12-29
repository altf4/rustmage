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
                ChoiceColor::Green,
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
                        1,
                        &[ChoiceColor::Green; 2],
                    ))
                },
                one(TargetRule::CREATURE),
                &[Instruction::grow(Subject::Targets, 3, 3)],
            )
        },
    ],
    ..CardRules::EMPTY
};
