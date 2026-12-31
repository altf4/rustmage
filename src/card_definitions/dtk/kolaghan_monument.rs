pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::TAP_BLACK,
        ActivatedAbility::TAP_RED,
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(
                4,
                &[ChoiceColor::Black, ChoiceColor::Red],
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
                colors: Some(colors::BLACK | colors::RED),
                base_size: None,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
