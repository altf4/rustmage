// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_BLACK,
        ActivatedAbility::TAP_GREEN,
        ActivatedAbility {
            exhaust: false,
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            cost: ActivationCost {
                colored: [0, 0, 1, 0, 1, 0],
                generic: 2,
                alternatives: &[],
                additional: None,
                mana_component: true,
                tap: true,
                sacrifice: true,
                exile_self: false,
                discard: false,
                life: 0,
                remove: None,
                loyalty: None,
            },
            targets: one(TargetRule::Union(&[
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
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                2,
            )],
            sorcery: true,
            once_per_turn: false,
        },
    ],
    ..CardRules::EMPTY
};
