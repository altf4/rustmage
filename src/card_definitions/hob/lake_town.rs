// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_WHITE,
        ActivatedAbility::TAP_BLUE,
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost {
                    tap: true,
                    sacrifice: true,
                    ..ActivationCost::mana(ManaCost::with_symbols(
                        2,
                        &[ChoiceColor::White, ChoiceColor::Blue],
                    ))
                },
                one(TargetRule::Filtered {
                    base: &TargetRule::your_permanent(0),
                    predicate: &TargetPredicate::Subtype("Human"),
                }),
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
