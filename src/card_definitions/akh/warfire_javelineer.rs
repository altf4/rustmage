// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::Damage(AmountValue::Stat(StatValue::Count(
            CountFilter::in_your_graveyard(4 | 8),
        )))],
    }],
    ..CardRules::EMPTY
};
