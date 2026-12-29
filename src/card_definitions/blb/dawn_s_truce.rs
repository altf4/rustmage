pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::GiveGift,
            Instruction::PlayerHexproofThisTurn,
            Instruction::GrantPermanentsThisTurn(Keywords::HEXPROOF),
            Instruction::IfGift {
                promised: true,
                skip: 1,
            },
            Instruction::GrantPermanentsThisTurn(Keywords::INDESTRUCTIBLE),
        ],
    ),
    extras: &CardExtras {
        gift: {
            const SPEC: GiftSpec = GiftSpec {
                kind: GiftKind::Card,
                token: None,
                promised_targets: TargetPlan::NONE,
            };
            Some(SPEC)
        },
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
