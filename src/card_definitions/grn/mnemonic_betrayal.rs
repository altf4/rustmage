pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileGraveyardRememberCards(PlayerSet::Opponent),
            Instruction::ScheduleStepWithExiledResult {
                step: TriggerStep::End,
                relation: CastRelation::Any,
                ability: 0,
            },
            Instruction::GrantExiledResultFlexibleCast,
            Instruction::ExileResolvingSpell,
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DelayedStepIfAnyExiledCards,
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnDelayedExiledCardsToGraveyards],
    }],
    ..CardRules::EMPTY
};
