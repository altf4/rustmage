pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::MayPayCosts {
                costs: &[ResolutionCost {
                    objects: Some(ResolutionObjectCost {
                        cost: AdditionalCost {
                            kind: EffectChoiceKind::ReturnToHand,
                            filter: SacrificeFilter::LAND,
                        },
                        count: 1,
                    }),
                    ..ResolutionCost::FREE
                }],
                skip: 1,
            },
            Instruction::Reflexive { ability: 1 },
        ]),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::damage_players(PlayerSet::Opponent, 2)],
        ),
    ],
    ..CardRules::EMPTY
};
