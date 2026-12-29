const NEW_NON_HUMAN: TargetRule = TargetRule::Filtered {
    base: &TargetRule::Filtered {
        base: &TargetRule::CREATURE,
        predicate: &TargetPredicate::WithoutSubtype("Human"),
    },
    predicate: &TargetPredicate::EnteredBattlefieldThisTurn,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(2))
            },
            one(NEW_NON_HUMAN),
            &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                2,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
