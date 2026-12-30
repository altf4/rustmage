// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::White])),
        one(TargetRule::Union(&[
            TargetRule::Filtered {
                base: &PERMANENT,
                predicate: &TargetPredicate::Subtype("Mount"),
            },
            TargetRule::Filtered {
                base: &PERMANENT,
                predicate: &TargetPredicate::Subtype("Vehicle"),
            },
        ])),
        &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::PlusOne,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
const PERMANENT: TargetRule = TargetRule::PERMANENT;
