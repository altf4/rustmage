pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::SacrificeAndDiscardCard,
                    filter: SacrificeFilter::CREATURE,
                }),
                life: 2,
                ..ActivationCost::TAP
            },
            &[Instruction::create_tokens(Card::from_catalogue_id(9837), 1)],
        )
    }],
    ..CardRules::EMPTY
};
