pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: true,
        }),
        &[
            Instruction::RevealHandDiscard { excluded_kinds: 2 },
            Instruction::EnsureArmy {
                player: PlayerSet::Controller,
                token: Card::from_catalogue_id(15270),
            },
            Instruction::Amass {
                player: PlayerSet::Controller,
                amount: AmountValue::Fixed(2),
                subtype: &["Orc"],
                remember: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};
