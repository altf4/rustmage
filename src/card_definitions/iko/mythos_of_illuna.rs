pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PERMANENT),
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::ManaSpentOfColor(ChoiceColor::Red),
                minimum: 1,
                skip: 3,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::ManaSpentOfColor(ChoiceColor::Green),
                minimum: 1,
                skip: 2,
            },
            Instruction::CreateTargetCopyWithTrigger {
                ability: 0,
                nonlegendary: false,
            },
            Instruction::Skip(1),
            Instruction::CreateCopyToken {
                subject: Subject::Targets,
                amount: 1,
            },
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CopiedTemplate(&TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::SourceCreature,
        }),
        targets: TargetPlan::up_to(1, TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::FightSource],
    }],
    ..CardRules::EMPTY
};
