pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::tap_for_colors::<{ colors::BLUE | colors::RED }>(),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(
                2,
                &[ChoiceColor::Blue, ChoiceColor::Red],
            )),
            &[Instruction::AnimateSourceColoredWithAbility {
                spec: &AnimationSpec {
                    creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
                    base: Some((1, 4)),
                    ..AnimationSpec::UNTIL_END_OF_TURN
                },
                colors: colors::BLUE | colors::RED,
                kind: rustmage_core::engine::SelfGrantedAbilityKind::Activated { ability: 2 },
            }],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::ZERO),
            &[Instruction::SwitchPowerToughnessUntilEndOfTurn(
                Subject::Source,
            )],
        ),
    ],
    extras: &CardExtras {
        self_granted_activation_templates: &[2],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
