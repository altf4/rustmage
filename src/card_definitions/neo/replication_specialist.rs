pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::FilteredEntersYou(EntryPredicate::NontokenArtifact),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayMana {
                cost: ManaCost {
                    generic: 1,
                    colored: [0, 1, 0, 0, 0, 0],
                },
                skip: 1,
            },
            Instruction::CreateCopyToken {
                subject: Subject::Entering,
                amount: 1,
            },
        ],
    }],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
