pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfLeaves,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::draw(2),
            Instruction::Draw(PlayerSet::Opponent, AmountValue::Fixed(1)),
        ],
    }],
    ..CardRules::EMPTY
};
