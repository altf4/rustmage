// Draw only when the optional discard actually occurs.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    triggers: &[TriggeredAbility::attacks(
        &Instruction::may_discard_to_draw(1, 1),
    )],
    activated: &[
        ActivatedAbility::tap_for_colors::<{ colors::BLACK | colors::RED }>(),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(
                1,
                &[ChoiceColor::Black, ChoiceColor::Red],
            )),
            &[Instruction::ChangeForm {
                subject: Subject::Source,
                mode: AnimationTypeMode::AddCreature,
                spec: &AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Additional(&["Insect"]),
                    base: Some((2, 3)),
                    keywords: Keywords::MENACE,
                    duration: AnimationDuration::EndOfTurn,
                },
                colors: Some(4 | 8),
                base_size: None,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
