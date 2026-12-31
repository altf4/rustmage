pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledCreatureAttacks,
        &[
            Instruction::LoseLife(PlayerSet::EventPlayer, AmountValue::Fixed(1)),
            Instruction::gain_life(1),
        ],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            alternatives: &[
                ManaCost::with_symbols(3, &[ChoiceColor::Red, ChoiceColor::White]),
                ManaCost::with_symbols(3, &[ChoiceColor::White; 2]),
            ],
            ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Red; 2]))
        },
        &[Instruction::RequireAndChooseOpposingBlocksThisTurn],
    )],
    ..CardRules::EMPTY
};
