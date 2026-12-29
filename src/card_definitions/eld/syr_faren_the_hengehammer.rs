pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::OTHER_CREATURE,
            predicate: &TargetPredicate::Attacking,
        }),
        program: &[Instruction::Grow {
            subject: Subject::Targets,
            amount: AmountValue::SourcePower,
            power: 1,
            toughness: 1,
        }],
    }],
    ..CardRules::EMPTY
};
