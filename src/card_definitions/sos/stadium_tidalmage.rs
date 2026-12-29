pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersOrAttacks,
        &[
            Instruction::may(2),
            Instruction::draw(1),
            Instruction::discard(1),
        ],
    )],
    ..CardRules::EMPTY
};
