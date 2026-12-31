pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::TAP_RED,
        ActivatedAbility::TAP_GREEN,
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(
                4,
                &[ChoiceColor::Red, ChoiceColor::Green],
            )),
            &[Instruction::ChangeForm {
                subject: Subject::Source,
                mode: AnimationTypeMode::AddCreature,
                spec: &AnimationSpec {
                    artifact: true,
                    creature_types: AnimationCreatureTypes::Named(&["Dragon"]),
                    base: Some((4, 4)),
                    keywords: Keywords::FLYING,
                    ..AnimationSpec::UNTIL_END_OF_TURN
                },
                colors: Some(colors::RED | colors::GREEN),
                base_size: None,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
