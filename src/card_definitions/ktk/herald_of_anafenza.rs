pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility::outlast(ManaCost::with_symbols(
        2,
        &[ChoiceColor::White],
    ))],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfOutlastActivated,
        &[Instruction::create_tokens(
            Card::from_catalogue_id(15994),
            1,
        )],
    )],
    ..CardRules::EMPTY
};
