pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[Instruction::create_tokens(Card(15995), 1)],
    )],
    activated: &[ActivatedAbility::ninjutsu(ManaCost::with_symbols(
        2,
        &[ChoiceColor::Blue],
    ))],
    ..CardRules::EMPTY
};
