pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::Exploit]),
        TriggeredAbility {
            condition: TriggerCondition::SelfExploits,
            targets: one(TargetRule::PLANESWALKER),
            program: &[Instruction::DESTROY],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_UPKEEP,
            &[Instruction::damage_players(PlayerSet::Controller, 1)],
        ),
    ],
    ..CardRules::EMPTY
};
