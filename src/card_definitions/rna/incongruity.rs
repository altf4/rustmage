pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Exile,
            Instruction::CreateTokensFor {
                players: PlayerSet::TargetController,
                token: Card::from_catalogue_id(11422),
                amount: 1,
                tapped: false,
            },
        ],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(11357)),

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
