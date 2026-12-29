const INCUBATOR: TargetRule = TargetRule::Filtered {
    base: &TargetRule::Filtered {
        base: &TargetRule::your_permanent(0),
        predicate: &TargetPredicate::Subtype("Incubator"),
    },
    predicate: &TargetPredicate::Token,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    extras: &CardExtras {
        x_symbols: 2,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::enters(&[
        Instruction::CreateTokensRepeatedEnteringWithCounters {
            token: Card::from_catalogue_id(6068),
            amount: AmountValue::ChosenX,
            kind: CounterKind::PlusOne,
            counters: 3,
        },
    ])],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(INCUBATOR),
        &[Instruction::TransformTarget],
    )],
    ..CardRules::EMPTY
};
