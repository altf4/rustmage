// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::OtherThanSource,
        }),
        program: &[
            Instruction::If {
                guard: StepGuard::SourceCreature,
                skip: 2,
            },
            Instruction::MayIfTargetGroupsPresent {
                groups: &[0],
                skip: 1,
            },
            Instruction::FightSource,
        ],
    }],
    ..CardRules::EMPTY
};
