pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    extras: &CardExtras {
        snow: true,
        activation_snow_costs: &[(0, 1)],
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::ZERO),
            &[Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::HASTE,
            }],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
                ..ActivationCost::ZERO
            },
            &[Instruction::AddMana(ManaProduction::colored(
                ChoiceColor::Red,
                1,
            ))],
        ),
    ],
    ..CardRules::EMPTY
};
