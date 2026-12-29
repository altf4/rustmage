pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::Grow {
                subject: Subject::Source,
                amount: AmountValue::Stat(StatValue::AllAttackingSubtype("Aurochs")),
                power: 1,
                toughness: 0,
            },
            Instruction::If {
                guard: StepGuard::at_least(StatValue::SourceAttacking, 1),
                skip: 2,
            },
            Instruction::IfSubjectSubtype {
                subject: Subject::Source,
                subtype: "Aurochs",
                skip: 1,
            },
            Instruction::grow(Subject::Source, -1, 0),
        ],
    }],
    ..CardRules::EMPTY
};
