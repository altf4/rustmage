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
        ActivatedAbility {
            cost: ActivationCost {
                generic: 2,
                mana_component: true,
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Union(&[
                animal(&TargetPredicate::Subtype("Bird")),
                animal(&TargetPredicate::Subtype("Cat")),
                animal(&TargetPredicate::Subtype("Dog")),
                animal(&TargetPredicate::Subtype("Goat")),
                animal(&TargetPredicate::Subtype("Ox")),
                animal(&TargetPredicate::Subtype("Snake")),
            ])),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                1,
            )],
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            sorcery: false,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
        },
    ],
    ..CardRules::EMPTY
};
