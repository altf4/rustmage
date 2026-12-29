pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            sorcery: true,
            once_per_turn: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::ZERO),
                &[Instruction::PutHandFiltered {
                    filter: SearchFilter::AllOf(&[
                        SearchFilter::BasicLand,
                        SearchFilter::Subtype("Forest"),
                    ]),
                    skip: 0,
                }],
            )
        },
        ActivatedAbility::untargeted(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            &[Instruction::AddMana(ManaProduction::colored(
                ChoiceColor::Green,
                2,
            ))],
        ),
    ],
    ..CardRules::EMPTY
};
