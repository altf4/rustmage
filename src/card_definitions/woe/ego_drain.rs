// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::RevealHandDiscard {
                excluded_kinds: LAND_KIND,
            },
            Instruction::If {
                guard: StepGuard::at_most(
                    StatValue::Count(CountFilter {
                        subtype: Some("Faerie"),
                        ..CountFilter::controlled(0)
                    }),
                    0,
                ),
                skip: 1,
            },
            Instruction::exile_from_hand(PlayerSet::Controller, 1),
        ],
    ),
    ..CardRules::EMPTY
};
