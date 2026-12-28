// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::ControlledCreatureWithKeywordAttackDeclaration(
                Keywords::FLYING,
            ),
            targets: TargetPlan::NONE,
            program: &[
                Instruction::draw(1),
                Instruction::DiscardOneNonlandReflexive(1),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::creature_you_control()),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                1,
            )],
        },
    ],
    ..CardRules::EMPTY
};
