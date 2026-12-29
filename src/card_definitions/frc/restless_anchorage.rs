// The land retains its abilities and types when animated.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    triggers: &[TriggeredAbility::attacks(&[Instruction::create_tokens(
        Card::from_catalogue_id(5284),
        1,
    )])],
    activated: &[
        ActivatedAbility::tap_for_colors::<{ colors::WHITE | colors::BLUE }>(),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(
                1,
                &[ChoiceColor::White, ChoiceColor::Blue],
            )),
            &[Instruction::AnimateSourceColored(
                AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Additional(&["Bird"]),
                    base: Some((2, 3)),
                    keywords: Keywords::FLYING,
                    duration: AnimationDuration::EndOfTurn,
                },
                1 | 2,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
