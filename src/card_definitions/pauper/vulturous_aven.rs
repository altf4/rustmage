pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::Exploit]),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfExploits,
            &[Instruction::draw(2), Instruction::lose_life(2)],
        ),
    ],
    ..CardRules::EMPTY
};
