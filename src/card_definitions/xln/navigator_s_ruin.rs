pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Attacked,
        },
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(4))],
    }],
    ..CardRules::EMPTY
};
