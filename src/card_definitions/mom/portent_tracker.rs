// Directly authored from the pinned Oracle and XMage implementation.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::LAND),
            &[Instruction::Untap(Subject::Targets)],
        ),
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::TAP,
                one(TargetRule::BATTLE),
                &[
                    Instruction::IfLiveTarget {
                        predicate: LiveTargetPredicate::BattleProtectedByOpponent,
                        skip: 2,
                    },
                    Instruction::RemoveCountersOfKind {
                        subject: Subject::Targets,
                        kind: CounterKind::Defense,
                        amount: AmountValue::Fixed(1),
                    },
                    Instruction::Skip(1),
                    Instruction::put_counters(Subject::Targets, CounterKind::Defense, 1),
                ],
            )
        },
    ],
    ..CardRules::EMPTY
};
