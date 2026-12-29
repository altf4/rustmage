pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::Discard,
                    filter: SacrificeFilter::LAND,
                }),
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red]))
            },
            one(TargetRule::Any),
            &[Instruction::damage(2)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Green])),
            &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnTappedPermanentToHand,
                players: PlayerSet::Controller,
                filter: SacrificeFilter::LAND,
                amount: AmountValue::Fixed(1),
                optional_skip: None,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
