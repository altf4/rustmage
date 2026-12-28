pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::TRAMPLE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::gain_life(3), Instruction::draw(1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::OtherFilteredEntersYou(
                EntryPredicate::CreaturePowerAtLeast(4),
            ),
            targets: TargetPlan::NONE,
            program: &[Instruction::gain_life(3), Instruction::draw(1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfNontokenDies,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateCopyTokenWithExceptions {
                subject: Subject::Source,
                amount: 1,
                exceptions: CopyExceptions::ARTIFACT,
            }],
        },
    ],
    ..CardRules::EMPTY
};
