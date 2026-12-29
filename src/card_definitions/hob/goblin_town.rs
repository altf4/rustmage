// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_BLACK,
        ActivatedAbility::TAP_RED,
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::mana_and_tap(ManaCost::with_symbols(
                    2,
                    &[ChoiceColor::Black, ChoiceColor::Red],
                ))
                .with_self_sacrifice(),
                one(TargetRule::Union(&[
                    TargetRule::Filtered {
                        base: &TargetRule::your_permanent(0),
                        predicate: &TargetPredicate::Subtype("Goblin"),
                    },
                    TargetRule::Filtered {
                        base: &TargetRule::your_permanent(0),
                        predicate: &TargetPredicate::Subtype("Orc"),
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
