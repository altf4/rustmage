const SOLDIER: Card = Card::from_catalogue_id(11155);
const ANGEL: Card = Card::from_catalogue_id(5569);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: SOLDIER,
                amount: AmountValue::ChosenX,
                tapped: false,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::ChosenX,
                minimum: 10,
                skip: 1,
            },
            Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: ANGEL,
                amount: AmountValue::ChosenX,
                tapped: false,
            },
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
