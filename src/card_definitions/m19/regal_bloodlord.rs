pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::Any,
            guard: StepGuard::GainedLife,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card(5276), 1)],
    }],
    ..CardRules::EMPTY
};
