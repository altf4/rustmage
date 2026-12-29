pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[
        ActivatedAbility::TAP_ANY_COLOR,
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::mana_and_tap(ManaCost::with_symbols(2, &[ChoiceColor::Green])),
                one(TargetRule::Filtered {
                    base: &TargetRule::PERMANENT,
                    predicate: &TargetPredicate::Subtype("Spider"),
                }),
                &[Instruction::put_counters(
                    Subject::Targets,
                    CounterKind::PlusOne,
                    1,
                )],
            )
        },
    ],
    ..CardRules::EMPTY
};
