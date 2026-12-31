pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::tap_for_colors::<{ colors::GREEN | colors::BLUE }>(),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(
                2,
                &[ChoiceColor::Green, ChoiceColor::Blue],
            )),
            &[Instruction::ChangeForm {
                subject: Subject::Source,
                mode: AnimationTypeMode::AddCreature,
                spec: &AnimationSpec {
                    creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
                    base: Some((3, 3)),
                    keywords: Keywords::HEXPROOF,
                    ..AnimationSpec::UNTIL_END_OF_TURN
                },
                colors: Some(colors::GREEN | colors::BLUE),
                base_size: None,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
