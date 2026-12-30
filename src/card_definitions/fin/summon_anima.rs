pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::draw(1), Instruction::lose_life(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::draw(1), Instruction::lose_life(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::draw(1), Instruction::lose_life(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 4 },
            &[
                Instruction::sacrifice(PlayerSet::Opponent, SacrificeFilter::CREATURE, 1),
                Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(3)),
            ],
        ),
    ],
    keywords: Keywords::MENACE,
    ..CardRules::EMPTY
};
