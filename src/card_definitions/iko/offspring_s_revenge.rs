pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::BeginCombat,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: one(TargetRule::Filtered {
            base: &TargetRule::in_your_graveyard(1),
            predicate: &TargetPredicate::Colors(1 | 4 | 8),
        }),
        program: &[
            Instruction::ExileAndCopyGraveyardCardRememberEntrants(&CopyExceptions {
                base: Some((1, 1)),
                ..CopyExceptions::NONE
            }),
            Instruction::GrantRememberedCreaturesUntilNextTurn(Keywords::HASTE),
        ],
    }],
    ..CardRules::EMPTY
};
