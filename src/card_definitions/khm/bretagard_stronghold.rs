pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_GREEN,
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost {
                    tap: true,
                    sacrifice: true,
                    ..ActivationCost::mana(ManaCost::with_symbols(
                        0,
                        &[ChoiceColor::White, ChoiceColor::White, ChoiceColor::Green],
                    ))
                },
                TargetPlan::up_to(2, TargetRule::YOUR_CREATURE),
                &[
                    Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
                    Instruction::GrantKeywords {
                        subject: Subject::Targets,
                        keywords: Keywords::VIGILANCE.union(Keywords::LIFELINK),
                    },
                ],
            )
        },
    ],
    ..CardRules::EMPTY
};
