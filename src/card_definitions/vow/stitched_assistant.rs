pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::Exploit]),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfExploits,
            &[Instruction::scry(1), Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
