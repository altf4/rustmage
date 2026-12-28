pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: one(TargetRule::Player {
            opponent_only: true,
        }),
        program: &[
            Instruction::MayPayCostsFor {
                players: PlayerSet::Targeted,
                costs: &[ResolutionCost {
                    objects: Some(ResolutionObjectCost {
                        cost: AdditionalCost::sacrifice(SacrificeFilter {
                            nonland: true,
                            tokens: Some(false),
                            ..SacrificeFilter::ANY
                        }),
                        count: 2,
                    }),
                    ..ResolutionCost::FREE
                }],
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::Draw(PlayerSet::Controller, 2),
        ],
    }],
    ..CardRules::EMPTY
};
