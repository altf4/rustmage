const TREASURE: Card = Card::from_catalogue_id(5302);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::DamageForExcess(AmountValue::ChosenX),
            Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: TREASURE,
                amount: AmountValue::ExcessDamage,
                tapped: true,
            },
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
