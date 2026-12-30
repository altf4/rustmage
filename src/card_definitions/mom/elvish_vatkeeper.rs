const INCUBATE: Instruction = Instruction::CreateTokensEnteringWithCounters {
    token: Card::from_catalogue_id(6068),
    amount: 1,
    kind: CounterKind::PlusOne,
    counters: AmountValue::Fixed(2),
};

const INCUBATOR: TargetRule = TargetRule::Filtered {
    base: &TargetRule::Filtered {
        base: &TargetRule::your_permanent(0),
        predicate: &TargetPredicate::Subtype("Incubator"),
    },
    predicate: &TargetPredicate::Token,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::enters(&[INCUBATE])],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(generic(5)),
        one(INCUBATOR),
        &[
            Instruction::TransformTarget,
            Instruction::DoubleCounterKind {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
            },
        ],
    )],
    ..CardRules::EMPTY
};
