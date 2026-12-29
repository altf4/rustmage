pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[Instruction::create_tokens(Card::from_catalogue_id(5296), 1)],
    )],
    extras: &CardExtras {
        disguise: Some(DisguiseSpec {
            mana: ManaCost::with_symbols(3, &[ChoiceColor::Green; 2]),
            alternatives: &[
                ManaCost::with_symbols(3, &[ChoiceColor::Blue, ChoiceColor::Green]),
                ManaCost::with_symbols(3, &[ChoiceColor::Blue; 2]),
            ],
            modifier: DisguiseCostModifier::None,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
