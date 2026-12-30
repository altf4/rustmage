pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            exile_self: true,
            ..ActivationCost::ZERO
        },
        &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::KeepGraveyardCardsThenExileOthers,
            players: PlayerSet::Opponent,
            filter: SacrificeFilter::ANY,
            amount: AmountValue::Fixed(2),
            optional_skip: None,
        }],
    )],
    ..CardRules::EMPTY
};
