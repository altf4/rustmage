const GREATEST: TargetPlan = one(TargetRule::Filtered {
    base: &TargetRule::creature_you_control(),
    predicate: &TargetPredicate::GreatestPowerYouControl,
});
const COUNTER: &[Instruction] = &[Instruction::PutCounters {
    subject: Subject::Targets,
    kind: CounterKind::PlusOne,
    amount: 1,
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: GREATEST,
            program: COUNTER,
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: GREATEST,
            program: COUNTER,
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: GREATEST,
            program: &[Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::FLYING
                    .union(Keywords::FIRST_STRIKE)
                    .union(Keywords::LIFELINK),
            }],
        },
    ],
    ..CardRules::EMPTY
};
