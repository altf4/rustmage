pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::GiveGift,
            Instruction::IfGift {
                promised: false,
                skip: 1,
            },
            Instruction::damage(2),
            Instruction::IfGift {
                promised: true,
                skip: 1,
            },
            Instruction::DamageWithController {
                damage: 2,
                controller_damage: AmountValue::Fixed(3),
            },
        ],
    ),
    extras: &CardExtras {
        gift: {
            const SPEC: GiftSpec = GiftSpec {
                kind: GiftKind::Treasure,
                token: Some(Card(5302)),
                promised_targets: one(TargetRule::CREATURE),
            };
            Some(SPEC)
        },
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
