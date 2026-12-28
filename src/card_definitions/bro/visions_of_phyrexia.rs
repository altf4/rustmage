pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::Upkeep,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::exile_and_play_this_turn(1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::End,
                relation: CastRelation::You,
                guard: StepGuard::NoCardPlayedFromExileThisTurn,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tapped_tokens(
                Card::from_catalogue_id(6972),
                1,
            )],
        },
    ],
    ..CardRules::EMPTY
};
