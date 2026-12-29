// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(
                CREATURE_KIND,
            ))),
        )],
    }],
    ..CardRules::EMPTY
};
