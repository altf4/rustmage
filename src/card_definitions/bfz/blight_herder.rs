pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfCast,
        &[
            Instruction::MayProcessExiled { amount: 2, skip: 1 },
            Instruction::create_tokens(Card(15990), 3),
        ],
    )],
    ..CardRules::EMPTY
};
