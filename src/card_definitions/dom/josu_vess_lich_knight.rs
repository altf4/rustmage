pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfKicked,
        &[Instruction::create_tokens(
            Card::from_catalogue_id(12119),
            8,
        )],
    )],
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::with_symbols(5, &[ChoiceColor::Black])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
