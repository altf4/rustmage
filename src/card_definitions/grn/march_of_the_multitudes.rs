// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card::from_catalogue_id(6078),
            amount: AmountValue::ChosenX,
            tapped: false,
        }],
    ),
    extras: &CardExtras {
        has_convoke: true,
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
