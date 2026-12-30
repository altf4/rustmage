pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::AttackPlayerOrPlaneswalkerWithPowerAtMost(1),
        &[Instruction::draw(1)],
    )],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(
                0,
                &[ChoiceColor::White, ChoiceColor::White, ChoiceColor::Green],
            ),
            ManaCost::with_symbols(
                0,
                &[ChoiceColor::White, ChoiceColor::Blue, ChoiceColor::Green],
            ),
            ManaCost::with_symbols(0, &[ChoiceColor::White; 3]),
        ],
        fixed_entry_counters: &[(CounterKind::Shield, 1)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
