pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(3))
        },
        &[
            Instruction::draw(1),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ExileGraveyardAsCostMatching(SearchFilter::Historic),
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(1),
                optional_skip: Some(0),
            },
            Instruction::discard_from(PlayerSet::Controller, AmountValue::MovedCountShortfall(1)),
        ],
    )],
    ..CardRules::EMPTY
};
