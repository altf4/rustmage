pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::RevealTopLandsToBattlefieldTapped(AmountValue::ChosenX),
            Instruction::If {
                guard: StepGuard::at_least(
                    StatValue::Count(CountFilter::in_your_graveyard(INSTANT_KIND | SORCERY_KIND)),
                    2,
                ),
                skip: 1,
            },
            Instruction::UntapRememberedMovedPermanents,
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
