pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::Exploit]),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfExploits,
            &[Instruction::sacrifice(
                PlayerSet::Opponent,
                SacrificeFilter::CREATURE,
                1,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
