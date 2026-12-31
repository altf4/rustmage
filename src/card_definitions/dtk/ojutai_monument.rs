pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::TAP_WHITE,
        ActivatedAbility::TAP_BLUE,
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(
                4,
                &[ChoiceColor::White, ChoiceColor::Blue],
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
                colors: Some(colors::WHITE | colors::BLUE),
                base_size: None,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
