pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::GiveGift,
            Instruction::DESTROY,
            Instruction::IfGift {
                promised: false,
                skip: 1,
            },
            Instruction::lose_life(2),
        ],
    ),
    extras: &CardExtras {
        gift: {
            const SPEC: GiftSpec = GiftSpec {
                kind: GiftKind::Food,
                token: Some(Card(5246)),
                promised_targets: one(TargetRule::CREATURE),
            };
            Some(SPEC)
        },
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
