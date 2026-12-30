pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: Card(5323),
                amount: AmountValue::ChosenX,
                tapped: false,
            },
            Instruction::grant_group(BattlefieldGroup::YOUR_CREATURES, Keywords::HASTE),
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
