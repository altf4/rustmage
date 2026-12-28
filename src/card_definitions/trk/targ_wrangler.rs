// Oracle reviewed; the pinned XMage class is absent.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 3),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::SourceAttackedThisTurn,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::sacrifice(
            PlayerSet::Controller,
            SacrificeFilter {
                nonland: true,
                ..SacrificeFilter::ANY
            },
            1,
        )],
    }],
    ..CardRules::EMPTY
};
