// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::MENACE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::creature_you_control()),
            program: &[Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::MinusOne,
                amount: 2,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::OtherControlledPermanentWithSubtypeDies {
                subtypes: &["Zombie"],
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::LoseLife(PlayerSet::Opponent, 1)],
        },
    ],
    ..CardRules::EMPTY
};
