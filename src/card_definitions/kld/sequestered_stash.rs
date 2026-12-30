pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(4)).with_self_sacrifice(),
            &[
                Instruction::mill(PlayerSet::Controller, 5),
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::PutOwnedGraveyardCardOnTop {
                        kinds: ARTIFACT_KIND,
                    },
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter::ANY,
                    amount: AmountValue::Fixed(1),
                    optional_skip: Some(0),
                },
            ],
        ),
    ],
    ..CardRules::EMPTY
};
