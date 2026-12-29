// Direct typed Oracle behavior; full XMage source pinned in paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card(5350), 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                guard: StepGuard::Expression {
                    value: StatValue::CardLeftGraveyardThisTurn,
                    minimum: Some(1),
                    maximum: None,
                },
                event: &TriggerCondition::YouAttack,
            },
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Attacking,
            }),
            program: &[Instruction::grow(Subject::Targets, 2, 0)],
        },
    ],
    ..CardRules::EMPTY
};
