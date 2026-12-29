pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: Card::from_catalogue_id(8984),
                amount: AmountValue::ChosenX,
                tapped: true,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::ChosenX,
                minimum: 6,
                skip: 1,
            },
            // Every Plains is already excluded by the land exemption.
            Instruction::DestroyOtherPermanentsExcept {
                kinds: CREATURE_KIND | LAND_KIND,
                subtype: "Plains",
            },
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
