// Whole-card typed Oracle behavior; full XMage source pinned beside this file.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Discard any number, then draw that many.",
            targets: one(TargetRule::PLAYER),
            program: &[Instruction::DiscardThenDraw {
                players: PlayerSet::Targeted,
                count: DiscardCount::Any,
                bonus: 0,
            }],
        },
        SpellMode {
            text: "Deal graveyard instant and sorcery count damage.",
            targets: one(object(1 | PLANESWALKER_KIND)),
            program: &[Instruction::Damage(AmountValue::Stat(StatValue::Count(
                CountFilter {
                    zone: CountZone::Graveyard,
                    relation: 0,
                    kind: 12,
                    exclude: 0,
                    subtype: None,
                    basic: false,
                    other: false,
                    cards_only: true,
                },
            )))],
        },
        SpellMode {
            text: "Both, in printed order.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::PLAYER),
                TargetSpec::one(object(1 | PLANESWALKER_KIND)),
            ]),
            program: &[
                Instruction::DiscardThenDraw {
                    players: PlayerSet::Targeted,
                    count: DiscardCount::Any,
                    bonus: 0,
                },
                Instruction::SelectGroup(1),
                Instruction::Damage(AmountValue::Stat(StatValue::Count(CountFilter {
                    zone: CountZone::Graveyard,
                    relation: 0,
                    kind: 12,
                    exclude: 0,
                    subtype: None,
                    basic: false,
                    other: false,
                    cards_only: true,
                }))),
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
