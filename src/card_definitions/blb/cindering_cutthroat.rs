pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            alternatives: &[ManaCost::with_symbols(1, &[ChoiceColor::Black])],
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red]))
        },
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::MENACE,
        }],
    )],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(2, &[ChoiceColor::Black])],
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::OpponentLostLife,
            amount: EntryCounterAmount::Fixed(1),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
