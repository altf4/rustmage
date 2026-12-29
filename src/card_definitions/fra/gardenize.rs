// Direct Oracle behavior and pinned XMage sources; admission awaits rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule::YOUR_CREATURE_DIES),
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::Charge,
                1,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_FIRST_MAIN,
            &[Instruction::add_mana(
                ManaUnit::Colored(ChoiceColor::Green),
                AmountValue::SourceCounterQuantity(CounterKind::Charge),
            )],
        ),
    ],
    ..CardRules::EMPTY
};
