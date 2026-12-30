// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Discard your hand, then draw cards equal to the number of cards in target opponent's hand.",
            targets: one(TargetRule::OPPONENT),
            program: &[
                Instruction::discard_hand(PlayerSet::Controller),
                Instruction::Draw(PlayerSet::Controller, AmountValue::TargetPlayerHandSize),
            ],
        },
        SpellMode::untargeted(
            "Discard your hand, then draw cards equal to the number of cards discarded this way.",
            &[
                Instruction::Discard {
                    players: PlayerSet::Controller,
                    amount: DiscardAmount::Hand,
                    remember: Some(DiscardResult::Count),
                },
                Instruction::Draw(PlayerSet::Controller, AmountValue::MovedCount),
            ],
        ),
    ]),
    ..CardRules::EMPTY
};
