pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: one(TargetRule::Filtered {
            base: &TargetRule::in_your_graveyard(0),
            predicate: &TargetPredicate::Name("Rekindling Phoenix"),
        }),
        program: &[
            Instruction::SacrificeSource,
            Instruction::ReturnGraveyardTargetsWithKeywordsUntilEndTurn(Keywords::HASTE),
        ],
    }],
    ..CardRules::EMPTY
};
