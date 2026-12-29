pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfTurnedFaceUp,
        &[Instruction::create_tapped_tokens(
            Card::from_catalogue_id(5256),
            2,
        )],
    )],
    extras: &CardExtras {
        disguise: Some(DisguiseSpec {
            mana: ManaCost::with_symbols(0, &[ChoiceColor::Red; 2]),
            alternatives: &[
                ManaCost::with_symbols(0, &[ChoiceColor::White, ChoiceColor::Red]),
                ManaCost::with_symbols(0, &[ChoiceColor::White; 2]),
            ],
            modifier: DisguiseCostModifier::None,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
