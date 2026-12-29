const TARGET: TargetPlan = one(TargetRule::in_your_graveyard(CREATURE_KIND));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TARGET,
        &[
            Instruction::GiveGift,
            Instruction::CaptureEntryResult,
            Instruction::return_targets(ReturnSpec::OWNER),
            Instruction::IfGift {
                promised: true,
                skip: 1,
            },
            Instruction::CopyNonlegendaryEntryResult { base: (1, 1) },
        ],
    ),
    extras: &CardExtras {
        gift: Some(GiftSpec {
            kind: GiftKind::Card,
            token: None,
            promised_targets: TARGET,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
