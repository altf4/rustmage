pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::your_permanent(0),
            predicate: &TargetPredicate::Subtype("Human"),
        }),
        program: &[
            Instruction::May { skip: 1 },
            Instruction::SetBaseStatsFromSource {
                subject: Subject::Targets,
            },
        ],
    }],
    ..CardRules::EMPTY
};
