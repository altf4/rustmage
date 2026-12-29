pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_END_STEP,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::ControllerLifeAboveStarting { minimum: 1 }),
                minimum: 1,
                skip: 2,
            },
            Instruction::draw(1),
            Instruction::Skip(1),
            Instruction::gain_life(2),
        ],
    }],
    ..CardRules::EMPTY
};
