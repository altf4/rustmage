const PERMANENT: TargetRule = TargetRule::PERMANENT;

const fn animal(predicate: &'static TargetPredicate) -> TargetRule {
    TargetRule::Filtered {
        base: &PERMANENT,
        predicate,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(2))
            },
            one(TargetRule::Union(&[
                animal(&TargetPredicate::Subtype("Bird")),
                animal(&TargetPredicate::Subtype("Cat")),
                animal(&TargetPredicate::Subtype("Dog")),
                animal(&TargetPredicate::Subtype("Goat")),
                animal(&TargetPredicate::Subtype("Ox")),
                animal(&TargetPredicate::Subtype("Snake")),
            ])),
            &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                1,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
