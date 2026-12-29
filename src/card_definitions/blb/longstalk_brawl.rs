// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::YOUR_CREATURE),
            TargetSpec::one(TargetRule::OPPOSING_CREATURE),
        ]),
        &[
            Instruction::GiveGift,
            Instruction::IfGift {
                promised: true,
                skip: 1,
            },
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::Fight {
                source: 0,
                recipient: 1,
            },
        ],
    ),
    triggers: &[],
    activated: &[],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Never,
    keywords: Keywords::NONE,
    extras: &CardExtras {
        gift: {
            const SPEC: GiftSpec = GiftSpec {
                kind: GiftKind::TappedFish,
                token: Some(Card(5317)),
                promised_targets: TargetPlan::Groups(&[
                    TargetSpec::one(TargetRule::YOUR_CREATURE),
                    TargetSpec::one(TargetRule::OPPOSING_CREATURE),
                ]),
            };
            Some(SPEC)
        },
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
