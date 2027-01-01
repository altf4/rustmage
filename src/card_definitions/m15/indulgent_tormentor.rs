pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: one(TargetRule::OPPONENT),
        program: &[
            Instruction::MayPayCosts {
                payer: PlayerSet::Targeted,
                costs: &[
                    ResolutionCost {
                        objects: Some(ResolutionObjectCost {
                            cost: AdditionalCost::sacrifice(SacrificeFilter::CREATURE),
                            count: 1,
                        }),
                        ..ResolutionCost::FREE
                    },
                    ResolutionCost::life(AmountValue::Fixed(3)),
                ],
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::draw(1),
        ],
    }],
    ..CardRules::EMPTY
};
