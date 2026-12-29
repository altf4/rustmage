pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &Instruction::may_discard_to_draw(1, 1),
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &Instruction::may_discard_to_draw(1, 1),
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::AddMana(ManaProduction::colored(
                ChoiceColor::Red,
                1,
            ))],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 4 },
            &[Instruction::AddMana(ManaProduction::colored(
                ChoiceColor::Red,
                1,
            ))],
        ),
    ],
    ..CardRules::EMPTY
};
