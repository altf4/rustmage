// Oracle and official Star Trek release notes reviewed; XMage class absent at the pinned revision.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 6),
    keywords: Keywords::VIGILANCE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Ward,
            targets: TargetPlan::NONE,
            program: &[Instruction::counter_unless_pay(CounterSubject::Related, 2)],
        },
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::End,
                relation: CastRelation::Any,
                guard: StepGuard::Expression {
                    value: StatValue::DilemmasFacedThisTurn,
                    minimum: Some(1),
                    maximum: None,
                },
            },
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::ExileTargetLibraryUntilNonlandCastFree],
        },
    ],
    ..CardRules::EMPTY
};
