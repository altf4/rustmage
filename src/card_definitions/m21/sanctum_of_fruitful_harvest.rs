const SHRINES: AmountValue = AmountValue::Stat(StatValue::Count(CountFilter {
    subtype: Some("Shrine"),
    ..CountFilter::controlled(0)
}));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_FIRST_MAIN,
        &[Instruction::add_mana(ManaUnit::AnyColor, SHRINES)],
    )],
    ..CardRules::EMPTY
};
