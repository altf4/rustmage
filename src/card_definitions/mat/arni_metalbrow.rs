pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledCreatureAttacksOrEntersAttacking,
        &[
            Instruction::may_pay(
                &[ResolutionCost::mana(ManaCost::with_symbols(
                    1,
                    &[ChoiceColor::Red],
                ))],
                1,
            ),
            Instruction::PutHandCreatureAttackingBelowEventManaValue,
        ],
    )],
    ..CardRules::EMPTY
};
