pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersOrTurnsFaceUp,
        &[Instruction::create_tokens(Card::from_catalogue_id(5266), 1)],
    )],
    extras: &CardExtras {
        disguise: Some(DisguiseSpec {
            mana: ManaCost::with_symbols(0, &[ChoiceColor::Blue; 2]),
            alternatives: &[
                ManaCost::with_symbols(0, &[ChoiceColor::Blue, ChoiceColor::Red]),
                ManaCost::with_symbols(0, &[ChoiceColor::Red; 2]),
            ],
            modifier: DisguiseCostModifier::None,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
