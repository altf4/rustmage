pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::graveyard(CREATURE_KIND, TargetRelation::Any)),
            TargetSpec::one(TargetRule::CREATURE),
        ]),
        &[
            Instruction::exile_counted(CREATURE_KIND),
            Instruction::if_any_counted(3),
            Instruction::RememberCount(AmountValue::TargetCreaturePower),
            Instruction::SelectGroup(1),
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: AmountValue::MovedCount,
            },
        ],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(20001)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
