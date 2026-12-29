// The attack trigger grows the other creatures present when it resolves.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    triggers: &[TriggeredAbility::attacks(&[Instruction::grow_group(
        BattlefieldGroup::YOUR_OTHER_CREATURES,
        1,
        1,
    )])],
    activated: &[
        ActivatedAbility::tap_for_colors::<{ colors::WHITE | colors::GREEN }>(),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(
                2,
                &[ChoiceColor::White, ChoiceColor::Green],
            )),
            &[Instruction::AnimateSourceColored(
                AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Additional(&["Llama"]),
                    base: Some((3, 3)),
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::EndOfTurn,
                },
                1 | 16,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
