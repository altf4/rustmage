const TAP_MANA: ActivatedAbility =
    ActivatedAbility::tap_for_colors::<{ colors::WHITE | colors::BLACK }>();
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        TAP_MANA,
        ActivatedAbility {
            cost: ActivationCost {
                life: 1,
                ..TAP_MANA.cost
            },
            program: &[Instruction::AddMana(ManaProduction::Choice {
                mask: colors::BLUE | colors::RED | colors::GREEN,
                amount: 1,
            })],
            ..TAP_MANA
        },
        ActivatedAbility {
            guard: ActivationGuard::OncePerIncarnation(&ActivationGuard::Always),
            cost: ActivationCost::mana(generic(7)),
            program: &[
                Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 7),
                Instruction::animate(
                    Subject::Source,
                    &AnimationSpec {
                        artifact: false,
                        creature_types: AnimationCreatureTypes::Additional(&["Spirit"]),
                        base: Some((0, 0)),
                        keywords: Keywords::NONE,
                        duration: AnimationDuration::Permanent,
                    },
                ),
            ],
            ..TAP_MANA
        },
    ],
    ..CardRules::EMPTY
};
