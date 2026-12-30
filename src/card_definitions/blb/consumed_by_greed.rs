pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::GiveGift,
            Instruction::SacrificeGreatestPower(PlayerSet::Targeted),
            Instruction::IfGift {
                promised: true,
                skip: 2,
            },
            Instruction::SelectGroup(1),
            Instruction::RETURN_TO_HAND,
        ],
    ),
    extras: &CardExtras {
        gift: {
            const SPEC: GiftSpec = GiftSpec {
                kind: GiftKind::Card,
                token: None,
                promised_targets: TargetPlan::Groups(&[
                    TargetSpec::one(TargetRule::OPPONENT),
                    TargetSpec::one(TargetRule::in_your_graveyard(CREATURE_KIND)),
                ]),
            };
            Some(SPEC)
        },
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
