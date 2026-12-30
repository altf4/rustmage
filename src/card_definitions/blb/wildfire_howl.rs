// One simultaneous damage event after the optional gift draw.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::GiveGift,
            Instruction::affect_group(
                BattlefieldGroup::CREATURES,
                BattlefieldGroupEffect::Damage {
                    amount: AmountValue::Fixed(2),
                    players: GroupDamagePlayers::None,
                    target_amount: 1,
                    exile_if_dies: None,
                },
            ),
        ],
    ),
    extras: &CardExtras {
        gift: {
            const SPEC: GiftSpec = GiftSpec {
                kind: GiftKind::Card,
                token: None,
                promised_targets: one(TargetRule::Any),
            };
            Some(SPEC)
        },
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
