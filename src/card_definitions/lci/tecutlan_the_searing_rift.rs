pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCastUsingSourceMana(CastFilter::Permanent),
        targets: TargetPlan::NONE,
        program: &[Instruction::Discover(AmountValue::CastSpellManaValue)],
    }],
    activated: &[ActivatedAbility::TAP_RED],
    ..CardRules::EMPTY
};
