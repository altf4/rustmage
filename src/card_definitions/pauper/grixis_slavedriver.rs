pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfLeaves,
        &[Instruction::create_tokens(Card(5258), 1)],
    )],
    activated: &[ActivatedAbility::unearth(ManaCost::with_symbols(
        3,
        &[ChoiceColor::Black],
    ))],
    ..CardRules::EMPTY
};
