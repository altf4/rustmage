pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::MUTATE,
    extras: &CardExtras {
        mutate: Some(&MutateSpec {
            costs: &[ManaCost::with_symbols(
                0,
                &[ChoiceColor::Blue, ChoiceColor::Green],
            )],
            from_graveyard: false,
        }),
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(1))
        },
        &[Instruction::LookTopMayPutLandOntoBattlefieldElseHand],
    )],
    ..CardRules::EMPTY
};
