pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::in_your_graveyard(
            ARTIFACT_KIND | ENCHANTMENT_KIND,
        )),
        program: &[
            Instruction::MayPayCosts {
                costs: &[ResolutionCost {
                    objects: Some(ResolutionObjectCost {
                        cost: AdditionalCost {
                            kind: EffectChoiceKind::ExileGraveyardCards(1),
                            filter: SacrificeFilter::CREATURE,
                        },
                        count: 1,
                    }),
                    ..ResolutionCost::FREE
                }],
                skip: 1,
            },
            Instruction::RETURN_TO_HAND,
        ],
    }],
    ..CardRules::EMPTY
};
