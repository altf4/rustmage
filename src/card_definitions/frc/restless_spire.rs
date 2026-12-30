// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    triggers: &[TriggeredAbility::attacks(&[Instruction::scry(1)])],
    activated: &[
        ActivatedAbility::tap_for_colors::<{ colors::BLUE | colors::RED }>(),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(
                0,
                &[ChoiceColor::Blue, ChoiceColor::Red],
            )),
            &[Instruction::AnimateSourceColoredWithAbility {
                spec: &AnimationSpec {
                    creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
                    base: Some((2, 1)),
                    ..AnimationSpec::UNTIL_END_OF_TURN
                },
                colors: colors::BLUE | colors::RED,
                kind: rustmage_core::engine::SelfGrantedAbilityKind::OwnTurnFirstStrike,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
