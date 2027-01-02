pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::graveyard(CREATURE_KIND, TargetRelation::Any)),
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::one(TargetRule::YOUR_CREATURE),
            TargetSpec::one(TargetRule::Any),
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
            // Blood still resolves when Flesh failed to exile a card.
            Instruction::power_damage(&[2], 3),
        ],
    ),
    extras: &CardExtras {
        split_faces: Some([
            Card::from_catalogue_id(20002),
            Card::from_catalogue_id(20003),
        ]),
        fuse: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
