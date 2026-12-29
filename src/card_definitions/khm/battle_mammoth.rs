pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OpponentTargetsControlledPermanent,
        &[Instruction::may(1), Instruction::draw(1)],
    )],
    extras: &CardExtras {
        foretell_cost: Some(ManaCost::with_symbols(2, &[ChoiceColor::Green; 2])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
