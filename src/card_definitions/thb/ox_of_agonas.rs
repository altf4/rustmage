pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::DiscardHandRememberCount(PlayerSet::Controller),
        Instruction::draw(3),
    ])],
    extras: &CardExtras {
        escape_cost: Some((ManaCost::with_symbols(0, &[ChoiceColor::Red; 2]), 8)),
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::IfEscaped {
                escaped: 1,
                otherwise: 0,
            },
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
