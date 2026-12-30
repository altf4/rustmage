const TAP_MANA: ActivatedAbility =
    ActivatedAbility::tap_for_colors::<{ colors::WHITE | colors::BLACK }>();
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        TAP_MANA,
        ActivatedAbility::untargeted(
            ActivationCost {
                life: 1,
                ..ActivationCost::TAP
            },
            &[Instruction::AddMana(ManaProduction::Choice {
                mask: colors::BLUE | colors::RED | colors::GREEN,
                amount: 1,
            })],
        ),
        ActivatedAbility {
            guard: ActivationGuard::OncePerIncarnation(&ActivationGuard::Always),
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(generic(7)),
                &[
                    Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 7),
                    Instruction::animate(
                        Subject::Source,
                        &AnimationSpec {
                            creature_types: AnimationCreatureTypes::Additional(&["Spirit"]),
                            base: Some((0, 0)),
                            ..AnimationSpec::PERMANENT
                        },
                    ),
                ],
            )
        },
    ],
    ..CardRules::EMPTY
};
