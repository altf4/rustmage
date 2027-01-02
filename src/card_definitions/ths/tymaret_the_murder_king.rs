pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::OTHER_CREATURE)),
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red]))
            },
            one(TargetRule::Union(&[
                TargetRule::PLAYER,
                TargetRule::PLANESWALKER,
            ])),
            &[Instruction::damage(2)],
        ),
        ActivatedAbility {
            origin: ActivationOrigin::Graveyard,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    additional: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
                    ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
                },
                &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
            )
        },
    ],
    ..CardRules::EMPTY
};
