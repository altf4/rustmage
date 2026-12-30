// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::OPPONENT),
            TargetSpec::up_to(1, TargetRule::YOUR_CREATURE),
        ]),
        program: &[
            Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::Hone,
                amount: AmountValue::TargetPlayerCreatureCount,
            },
            Instruction::SelectGroup(1),
            Instruction::AttachSource,
        ],
    }],
    activated: &[ActivatedAbility::equip(generic(3))],
    ..CardRules::EMPTY
};
