pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfAttacks,
            guard: StepGuard::Expression {
                value: StatValue::OpponentHandSize,
                minimum: None,
                maximum: Some(2),
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::FLYING,
        }],
    }],
    extras: &CardExtras {
        adventure_identity: Some("Reaper of Night // Harvest Fear"),
        adventure_spell: Some(Card(10462)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
