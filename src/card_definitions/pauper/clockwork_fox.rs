pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfLeaves,
        &[
            Instruction::draw(2),
            Instruction::Draw(PlayerSet::Opponent, AmountValue::Fixed(1)),
        ],
    )],
    ..CardRules::EMPTY
};
