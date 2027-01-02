pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::AnyCreatureBlocks,
        &[Instruction::LoseLife(
            PlayerSet::EventObjectController,
            AmountValue::Fixed(1),
        )],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(
            1,
            &[ChoiceColor::Black, ChoiceColor::Red],
        )),
        &[Instruction::Regenerate(Subject::Source)],
    )],
    ..CardRules::EMPTY
};
