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
            targets: one(TargetRule::CREATURE_OR_PLANESWALKER),
            program: &[Instruction::damage_amount(AmountValue::Stat(
                StatValue::Count(CountFilter::in_your_graveyard(INSTANT_OR_SORCERY)),
            ))],
        },
        SpellMode {
            text: "Both, in printed order.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::PLAYER),
                TargetSpec::one(TargetRule::CREATURE_OR_PLANESWALKER),
            ]),
            program: &[
                Instruction::DiscardThenDraw {
                    players: PlayerSet::Targeted,
                    count: DiscardCount::Any,
                    bonus: 0,
                },
                Instruction::SelectGroup(1),
                Instruction::damage_amount(AmountValue::Stat(StatValue::Count(
                    CountFilter::in_your_graveyard(INSTANT_OR_SORCERY),
                ))),
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
