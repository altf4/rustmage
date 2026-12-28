pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayCosts {
                costs: &[ResolutionCost {
                    objects: Some(ResolutionObjectCost {
                        cost: AdditionalCost {
                            kind: EffectChoiceKind::ExileGraveyardCards(2),
                            filter: SacrificeFilter::CREATURE,
                        },
                        count: 2,
                    }),
                    ..ResolutionCost::FREE
                }],
                skip: 1,
            },
            Instruction::draw(1),
        ],
    }],
    ..CardRules::EMPTY
};
