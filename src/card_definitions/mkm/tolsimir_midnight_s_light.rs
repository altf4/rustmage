pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::LIFELINK,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card::from_catalogue_id(5686), 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                guard: StepGuard::SourceDeclaredAttackThisCombat,
                event: &TriggerCondition::ControlledSubtypeAttacks {
                    subtype: "Wolf",
                    exclude: false,
                    one_or_more: false,
                },
            },
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[Instruction::RequireSubjectCombat {
                subject: Subject::Targets,
                requirement: CombatRequirement::BlockEventAttacker,
                duration: CombatRequirementDuration::ThisCombat,
            }],
        },
    ],
    ..CardRules::EMPTY
};
