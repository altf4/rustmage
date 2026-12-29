pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[Instruction::ExileTopLibrary {
            players: PlayerSet::Targeted,
            amount: AmountValue::ChosenX,
            result: LibraryExile::Grant(ExileGrant {
                payment: ExilePayment::LifeInsteadOfMana,
                ..ExileGrant::play(ExileWindow::ThisTurn)
            }),
        }],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
