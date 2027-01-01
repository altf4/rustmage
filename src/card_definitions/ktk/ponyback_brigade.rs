pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersOrTurnsFaceUp,
        &[Instruction::create_tokens(Card::from_catalogue_id(5324), 3)],
    )],
    extras: &CardExtras {
        morph: Some(MorphSpec {
            mana: ManaCost::with_symbols(
                2,
                &[ChoiceColor::Red, ChoiceColor::White, ChoiceColor::Black],
            ),
            megamorph: false,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
