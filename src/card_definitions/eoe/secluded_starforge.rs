pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost {
                    additional: Some(AdditionalCost {
                        kind: EffectChoiceKind::TapXPermanents,
                        filter: SacrificeFilter::ARTIFACT,
                    }),
                    ..ActivationCost::mana_and_tap(generic(2))
                },
                one(TargetRule::CREATURE),
                &[Instruction::Grow {
                    subject: Subject::Targets,
                    amount: AmountValue::ChosenX,
                    power: 1,
                    toughness: 0,
                }],
            )
        },
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(5)),
            &[Instruction::create_tokens(Card(5309), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
