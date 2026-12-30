pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::RequireAllAttacksUntilNextTurn],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::AddMana(ManaProduction::colored(
                ChoiceColor::Red,
                3,
            ))],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::damage_players(PlayerSet::Opponent, 5)],
        ),
    ],
    ..CardRules::EMPTY
};
