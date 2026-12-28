pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::draw(3),
                Instruction::gain_life(6),
                Instruction::create_tokens(Card(5344), 3),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::End,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::discard(1),
                Instruction::lose_life(2),
                Instruction::sacrifice(PlayerSet::Controller, SacrificeFilter::CREATURE, 1),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfLeaves,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::discard(3),
                Instruction::lose_life(6),
                Instruction::sacrifice(PlayerSet::Controller, SacrificeFilter::CREATURE, 3),
            ],
        },
    ],
    ..CardRules::EMPTY
};
