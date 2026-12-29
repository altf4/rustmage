pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Ward,
            targets: TargetPlan::NONE,
            program: &[Instruction::counter_unless_pay(CounterSubject::Related, 2)],
        },
        TriggeredAbility {
            condition: TriggerCondition::EnlistBonus,
            targets: TargetPlan::NONE,
            program: &[Instruction::ResolveEnlistBonus],
        },
    ],
    ..CardRules::EMPTY
};
