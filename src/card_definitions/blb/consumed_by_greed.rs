// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::GiveGift,
            Instruction::SacrificeGreatestPower,
            Instruction::IfGift {
                promised: true,
                skip: 2,
            },
            Instruction::SelectGroup(1),
            Instruction::RETURN_TO_HAND,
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
