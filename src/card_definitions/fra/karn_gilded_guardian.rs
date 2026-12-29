// Authored from pinned Oracle and full XMage card and color-count helper; awaiting tests.
const OTHER_ARTIFACTS: CountFilter = CountFilter {
    other: true,
    ..CountFilter::controlled(ARTIFACT_KIND)
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility::enters(&[Instruction::Draw(
        PlayerSet::Controller,
        AmountValue::Stat(StatValue::Colors(OTHER_ARTIFACTS)),
    )])],
    keywords: Keywords::VIGILANCE.union(Keywords::TRAMPLE),
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(8, &[ChoiceColor::Green]),
            ManaCost::with_symbols(8, &[ChoiceColor::Red]),
            ManaCost::with_symbols(6, &[ChoiceColor::Red, ChoiceColor::Green]),
            ManaCost::with_symbols(8, &[ChoiceColor::Black]),
            ManaCost::with_symbols(6, &[ChoiceColor::Black, ChoiceColor::Green]),
            ManaCost::with_symbols(6, &[ChoiceColor::Black, ChoiceColor::Red]),
            ManaCost::with_symbols(
                4,
                &[ChoiceColor::Black, ChoiceColor::Red, ChoiceColor::Green],
            ),
            ManaCost::with_symbols(8, &[ChoiceColor::Blue]),
            ManaCost::with_symbols(6, &[ChoiceColor::Blue, ChoiceColor::Green]),
            ManaCost::with_symbols(6, &[ChoiceColor::Blue, ChoiceColor::Red]),
            ManaCost::with_symbols(
                4,
                &[ChoiceColor::Blue, ChoiceColor::Red, ChoiceColor::Green],
            ),
            ManaCost::with_symbols(6, &[ChoiceColor::Blue, ChoiceColor::Black]),
            ManaCost::with_symbols(
                4,
                &[ChoiceColor::Blue, ChoiceColor::Black, ChoiceColor::Green],
            ),
            ManaCost::with_symbols(
                4,
                &[ChoiceColor::Blue, ChoiceColor::Black, ChoiceColor::Red],
            ),
            ManaCost::with_symbols(
                2,
                &[
                    ChoiceColor::Blue,
                    ChoiceColor::Black,
                    ChoiceColor::Red,
                    ChoiceColor::Green,
                ],
            ),
            ManaCost::with_symbols(8, &[ChoiceColor::White]),
            ManaCost::with_symbols(6, &[ChoiceColor::White, ChoiceColor::Green]),
            ManaCost::with_symbols(6, &[ChoiceColor::White, ChoiceColor::Red]),
            ManaCost::with_symbols(
                4,
                &[ChoiceColor::White, ChoiceColor::Red, ChoiceColor::Green],
            ),
            ManaCost::with_symbols(6, &[ChoiceColor::White, ChoiceColor::Black]),
            ManaCost::with_symbols(
                4,
                &[ChoiceColor::White, ChoiceColor::Black, ChoiceColor::Green],
            ),
            ManaCost::with_symbols(
                4,
                &[ChoiceColor::White, ChoiceColor::Black, ChoiceColor::Red],
            ),
            ManaCost::with_symbols(
                2,
                &[
                    ChoiceColor::White,
                    ChoiceColor::Black,
                    ChoiceColor::Red,
                    ChoiceColor::Green,
                ],
            ),
            ManaCost::with_symbols(6, &[ChoiceColor::White, ChoiceColor::Blue]),
            ManaCost::with_symbols(
                4,
                &[ChoiceColor::White, ChoiceColor::Blue, ChoiceColor::Green],
            ),
            ManaCost::with_symbols(
                4,
                &[ChoiceColor::White, ChoiceColor::Blue, ChoiceColor::Red],
            ),
            ManaCost::with_symbols(
                2,
                &[
                    ChoiceColor::White,
                    ChoiceColor::Blue,
                    ChoiceColor::Red,
                    ChoiceColor::Green,
                ],
            ),
            ManaCost::with_symbols(
                4,
                &[ChoiceColor::White, ChoiceColor::Blue, ChoiceColor::Black],
            ),
            ManaCost::with_symbols(
                2,
                &[
                    ChoiceColor::White,
                    ChoiceColor::Blue,
                    ChoiceColor::Black,
                    ChoiceColor::Green,
                ],
            ),
            ManaCost::with_symbols(
                2,
                &[
                    ChoiceColor::White,
                    ChoiceColor::Blue,
                    ChoiceColor::Black,
                    ChoiceColor::Red,
                ],
            ),
            ManaCost::with_symbols(0, &ChoiceColor::ALL),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
