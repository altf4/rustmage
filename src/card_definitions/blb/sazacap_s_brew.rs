pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[
            Instruction::GiveGift,
            Instruction::Draw(PlayerSet::Targeted, AmountValue::Fixed(2)),
            Instruction::IfGift {
                promised: true,
                skip: 2,
            },
            Instruction::SelectGroup(1),
            Instruction::grow(Subject::Targets, 2, 0),
        ],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::DISCARD),
        gift: {
            const SPEC: GiftSpec = GiftSpec {
                kind: GiftKind::TappedFish,
                token: Some(Card(5317)),
                promised_targets: TargetPlan::Groups(&[
                    TargetSpec::one(TargetRule::PLAYER),
                    TargetSpec::one(TargetRule::YOUR_CREATURE),
                ]),
            };
            Some(SPEC)
        },
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
