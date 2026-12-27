// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 3),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::Any,
            guard: StepGuard::SourceAttackedOrBlockedThisTurn,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ShuffleSourceIntoOwnerLibrary],
    }],
    ..CardRules::EMPTY
};
