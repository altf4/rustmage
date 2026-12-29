// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[
        TriggeredAbility::PROWESS,
        TriggeredAbility {
            condition: TriggerCondition::SelfBecomesTapped,
            targets: one(TargetRule::PLAYER),
            program: &[Instruction::Mill(
                PlayerSet::Targeted,
                MillAmount::Amount(AmountValue::Stat(StatValue::Count(CountFilter {
                    subtype: Some("Lesson"),
                    ..CountFilter::in_your_graveyard(0)
                }))),
            )],
        },
    ],
    ..CardRules::EMPTY
};
