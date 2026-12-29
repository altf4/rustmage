pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::Exploit]),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfExploits,
            &[Instruction::exile_from_hand(PlayerSet::Opponent, 1)],
        ),
    ],
    ..CardRules::EMPTY
};
