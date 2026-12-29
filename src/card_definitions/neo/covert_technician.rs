pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[Instruction::PutHandFilteredUpTo {
            filter: SearchFilter::Artifact,
            maximum: AmountValue::DamageEventAmount,
        }],
    )],
    activated: &[ActivatedAbility::ninjutsu(ManaCost::with_symbols(
        1,
        &[ChoiceColor::Blue],
    ))],
    ..CardRules::EMPTY
};
