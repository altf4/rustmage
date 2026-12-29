// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(
            2,
            TargetRule::Object(ObjectTarget {
                kinds: CREATURE_KIND,
                max_mana: 2,
                ..ObjectTarget::YOUR_GRAVEYARD
            }),
        ),
        &[
            Instruction::GiveGift,
            Instruction::return_targets(ReturnSpec::OWNER),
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
                promised_targets: TargetPlan::up_to(
                    3,
                    TargetRule::Object(ObjectTarget {
                        kinds: CREATURE_KIND,
                        max_mana: 2,
                        ..ObjectTarget::YOUR_GRAVEYARD
                    }),
                ),
            };
            Some(SPEC)
        },
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
