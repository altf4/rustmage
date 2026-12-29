// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfEntersOrAttacks,
            &[Instruction::surveil(2)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_END_STEP,
            &[
                Instruction::MayPayCosts {
                    costs: &[ResolutionCost {
                        mana: ManaCost::with_symbols(
                            4,
                            &[
                                ChoiceColor::Blue,
                                ChoiceColor::Blue,
                                ChoiceColor::Black,
                                ChoiceColor::Black,
                            ],
                        ),
                        objects: Some(ResolutionObjectCost {
                            cost: AdditionalCost {
                                kind: EffectChoiceKind::ExileGraveyardCards(8),
                                filter: SacrificeFilter::ANY,
                            },
                            count: 8,
                        }),
                        ..ResolutionCost::FREE
                    }],
                    skip: 1,
                },
                Instruction::TransformSource,
            ],
        ),
    ],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
