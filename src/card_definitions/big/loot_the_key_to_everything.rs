// Directly authored from the paired complete Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[
        TriggeredAbility::ward::<1>(),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_UPKEEP,
            &[Instruction::exile_for_play(
                AmountValue::Stat(StatValue::CardTypes(CountFilter {
                    exclude: LAND_KIND,
                    other: true,
                    ..CountFilter::controlled(0)
                })),
                ExileWindow::ThisTurn,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
