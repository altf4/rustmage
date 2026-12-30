pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::tap_for_colors::<{ colors::BLACK | colors::GREEN }>(),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(
                1,
                &[ChoiceColor::Black, ChoiceColor::Green],
            )),
            &[Instruction::ChangeForm {
                subject: Subject::Source,
                mode: AnimationTypeMode::AddCreature,
                spec: &AnimationSpec {
                    creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
                    base: Some((2, 2)),
                    keywords: Keywords::DEATHTOUCH,
                    ..AnimationSpec::UNTIL_END_OF_TURN
                },
                colors: Some(colors::BLACK | colors::GREEN),
                base_size: None,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
