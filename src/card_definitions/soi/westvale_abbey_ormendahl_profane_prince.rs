pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    extras: &CardExtras::TRANSFORMING,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost {
                life: 1,
                ..ActivationCost::mana_and_tap(generic(5))
            },
            &[Instruction::create_tokens(
                Card::from_catalogue_id(18164),
                1,
            )],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::SacrificePermanents(5),
                    filter: SacrificeFilter::CREATURE,
                }),
                ..ActivationCost::mana_and_tap(generic(5))
            },
            &[
                Instruction::TransformSource,
                Instruction::Untap(Subject::Source),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
