pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::ExileGraveyardLinkedPositiveX(None),
                    filter: SacrificeFilter::CREATURE,
                }),
                ..ActivationCost::mana(ManaCost::with_symbols(
                    0,
                    &[
                        ChoiceColor::Blue,
                        ChoiceColor::Blue,
                        ChoiceColor::Black,
                        ChoiceColor::Black,
                    ],
                ))
            },
            &[
                Instruction::ActivationXWithMinimum {
                    symbols: 1,
                    minimum: 1,
                },
                Instruction::TransformSource,
            ],
        )
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersOrAttacks,
        &[Instruction::mill(PlayerSet::Controller, 1)],
    )],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
