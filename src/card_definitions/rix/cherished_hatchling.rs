// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::GrantSubtypeCastAsThoughFlashThisTurn("Dinosaur"),
                Instruction::ScheduleTurnTrigger {
                    event: TurnCallbackEvent::SpellCastSubtypeThisTurn("Dinosaur"),
                    ability: 1,
                    once: false,
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::DelayedTargetEvent,
            targets: TargetPlan::NONE,
            program: &[Instruction::GrantCastSpellTrigger(2)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Granted(&TriggerCondition::SelfEnters),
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
        },
    ],
    ..CardRules::EMPTY
};
