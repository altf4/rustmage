pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 8),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfCast,
        &[
            Instruction::MayProcessExiled { amount: 1, skip: 1 },
            Instruction::gain_life(5),
        ],
    )],
    ..CardRules::EMPTY
};
