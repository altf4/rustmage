pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[
            Instruction::GiveGift,
            Instruction::Draw(PlayerSet::Targeted, AmountValue::Fixed(3)),
            Instruction::IfGift {
                promised: true,
                skip: 3,
            },
            Instruction::SelectGroup(1),
            Instruction::Tap(Subject::Targets),
            Instruction::put_counters(Subject::Targets, CounterKind::Stun, 1),
        ],
    ),
    extras: &CardExtras {
        gift: {
            const SPEC: GiftSpec = GiftSpec {
                kind: GiftKind::TappedFish,
                token: Some(Card(5317)),
                promised_targets: TargetPlan::Groups(&[
                    TargetSpec::one(TargetRule::PLAYER),
                    TargetSpec::one(TargetRule::OPPOSING_CREATURE),
                ]),
            };
            Some(SPEC)
        },
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
