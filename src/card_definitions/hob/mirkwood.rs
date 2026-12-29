// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_BLACK,
        ActivatedAbility::TAP_GREEN,
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::mana_and_tap(ManaCost::with_symbols(
                    2,
                    &[ChoiceColor::Black, ChoiceColor::Green],
                ))
                .with_self_sacrifice(),
                one(TargetRule::Union(&[
                    TargetRule::Filtered {
                        base: &TargetRule::your_permanent(0),
                        predicate: &TargetPredicate::Subtype("Bear"),
                    },
                    TargetRule::Filtered {
                        base: &TargetRule::your_permanent(0),
                        predicate: &TargetPredicate::Subtype("Spider"),
                    },
                    TargetRule::Filtered {
                        base: &TargetRule::your_permanent(0),
                        predicate: &TargetPredicate::Subtype("Wolf"),
                    },
                ])),
                &[Instruction::put_counters(
                    Subject::Targets,
                    CounterKind::PlusOne,
                    2,
                )],
            )
        },
    ],
    ..CardRules::EMPTY
};
