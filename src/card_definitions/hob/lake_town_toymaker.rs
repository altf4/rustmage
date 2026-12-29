// Complete printed obligations from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            guard: StepGuard::Expression {
                value: StatValue::CardsDrawnThisTurn,
                minimum: Some(2),
                maximum: None,
            },
        },
        targets: one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
        program: &[
            Instruction::grow(Subject::Targets, 3, 0),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::FIRST_STRIKE,
            },
        ],
    }],
    ..CardRules::EMPTY
};
