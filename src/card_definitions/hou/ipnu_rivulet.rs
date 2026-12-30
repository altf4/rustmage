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
                ChoiceColor::Blue,
                1,
            ))],
        ),
        ActivatedAbility {
            sorcery: false,
            ..ActivatedAbility::battlefield(
                ActivationCost {
                    additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                        subtype: Some("Desert"),
                        ..SacrificeFilter::ANY
                    })),
                    ..ActivationCost::mana_and_tap(ManaCost::with_symbols(1, &[ChoiceColor::Blue]))
                },
                one(TargetRule::PLAYER),
                &[Instruction::mill(PlayerSet::Targeted, 4)],
            )
        },
    ],
    ..CardRules::EMPTY
};
