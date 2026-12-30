pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileTopLibrary {
                players: PlayerSet::Controller,
                amount: AmountValue::ChosenX,
                result: LibraryExile::Remember,
            },
            Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: Card::from_catalogue_id(5302),
                amount: AmountValue::MilledCardKinds {
                    any: 2,
                    excluded: 0,
                },
                tapped: false,
            },
            Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::MilledCardsOfColor(ChoiceColor::Blue),
            ),
            Instruction::DamagePlayers(
                PlayerSet::Opponent,
                AmountValue::MilledCardsOfColor(ChoiceColor::Red),
            ),
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
