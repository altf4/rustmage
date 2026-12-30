pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::ward::<1>(),
        TriggeredAbility {
            condition: TriggerCondition::YouAttack,
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Attacking,
            }),
            program: &[Instruction::Connive {
                subject: Subject::Targets,
                amount: AmountValue::Stat(StatValue::AttackingCreatures),
            }],
        },
    ],
    ..CardRules::EMPTY
};
