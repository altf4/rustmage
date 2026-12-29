pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCastUsingSourceMana(CastFilter::Permanent),
        &[Instruction::Discover(AmountValue::CastSpellManaValue)],
    )],
    activated: &[ActivatedAbility::TAP_RED],
    ..CardRules::EMPTY
};
