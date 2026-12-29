pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[Instruction::discard_from(
            PlayerSet::DamagedPlayer,
            AmountValue::Fixed(2),
        )],
    )],
    activated: &[ActivatedAbility::ninjutsu(ManaCost::with_symbols(
        3,
        &[ChoiceColor::Black],
    ))],
    ..CardRules::EMPTY
};
