pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::PLAYER),
        program: &[
            Instruction::Draw(PlayerSet::Targeted, AmountValue::Fixed(1)),
            Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(1)),
        ],
    }],
    ..CardRules::EMPTY
};
