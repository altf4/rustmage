pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::tap_for_colors::<{ colors::RED | colors::WHITE }>(),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(
                2,
                &[ChoiceColor::Red, ChoiceColor::White],
            )),
            &[Instruction::ChangeForm {
                subject: Subject::Source,
                mode: AnimationTypeMode::AddCreature,
                spec: &AnimationSpec {
                    creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
                    base: Some((2, 1)),
                    keywords: Keywords::DOUBLE_STRIKE,
                    ..AnimationSpec::UNTIL_END_OF_TURN
                },
                colors: Some(colors::RED | colors::WHITE),
                base_size: None,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
