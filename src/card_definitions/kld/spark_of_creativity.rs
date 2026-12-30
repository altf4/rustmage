pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::ExileTopLibrary {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(1),
                result: LibraryExile::Remember,
            },
            Instruction::may(2),
            Instruction::damage_amount(AmountValue::RememberedExileManaValue),
            Instruction::Skip(1),
            Instruction::GrantExiled(ExileGrant::play(ExileWindow::ThisTurn)),
        ],
    ),
    ..CardRules::EMPTY
};
