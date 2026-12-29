// Directly authored from the paired complete Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[
        TriggeredAbility::ward::<1>(),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_UPKEEP,
            &[Instruction::ExileTopPlay {
                player: PlayerSet::Controller,
                amount: AmountValue::Stat(StatValue::CardTypes(CountFilter {
                    exclude: LAND_KIND,
                    other: true,
                    ..CountFilter::controlled(0)
                })),
                next_turn: false,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
