pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(usize::MAX, TargetRule::CREATURE),
        program: &[
            Instruction::UpToTargets(AmountValue::Stat(StatValue::Devotion(ChoiceColor::Black))),
            Instruction::GrantTargetSelfAbilityUntilEndOfTurn(
                crate::engine::SelfGrantedAbilityKind::Intimidate,
            ),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HASTE,
            },
        ],
    }],
    ..CardRules::EMPTY
};
