const PERMANENT: TargetRule = object(0);

const fn animal(predicate: &'static TargetPredicate) -> TargetRule {
    TargetRule::Filtered {
        base: &PERMANENT,
        predicate,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::AddMana(ManaProduction::Fixed([
                0, 0, 0, 0, 0, 1,
            ]))],
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            sorcery: false,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
        },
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
            program: &[Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: 1,
            }],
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
