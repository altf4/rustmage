pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::may_pay_life(1, 1),
            Instruction::create_tokens(Card(5302), 1),
        ],
    }],
    ..CardRules::EMPTY
};
