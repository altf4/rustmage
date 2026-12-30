pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Cycled {
            first_each_turn: true,
        },
        &[Instruction::create_tokens(Card::from_catalogue_id(5241), 1)],
    )],
    activated: &[ActivatedAbility::cycling(generic(2))],
    ..CardRules::EMPTY
};
