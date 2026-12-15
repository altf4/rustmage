pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(0)),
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
        targets: TargetPlan::Single(TargetSpec {
            rule: TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: 1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            min: 0,
            max: 1,
        }),
        program: &[Instruction::FightSource],
    }],
    ..CardRules::EMPTY
};
