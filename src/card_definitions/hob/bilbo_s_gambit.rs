pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[
            Instruction::GiveGift,
            Instruction::ReturnSpellToHand,
            Instruction::IfGift {
                promised: true,
                skip: 1,
            },
            Instruction::ProhibitCastingThisTurn,
        ],
    ),
    extras: &CardExtras {
        gift: {
            const SPEC: GiftSpec = GiftSpec {
                kind: GiftKind::Treasure,
                token: Some(Card(5302)),
                promised_targets: one(TargetRule::SPELL),
            };
            Some(SPEC)
        },
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
