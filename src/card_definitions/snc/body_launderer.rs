// Typed implementation from the pinned Oracle and XMage sources.
const GRAVE_CREATURE: TargetRule = TargetRule::in_your_graveyard(1);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                nontoken: true,
                ..DepartureRule::YOUR_OTHER_CREATURE_DIES
            }),
            targets: TargetPlan::NONE,
            program: &[Instruction::connive(Subject::Source, 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Filtered {
                    base: &TargetRule::Filtered {
                        base: &GRAVE_CREATURE,
                        predicate: &TargetPredicate::WithoutSubtype("Rogue"),
                    },
                    predicate: &TargetPredicate::OtherThanPhysicalSource,
                },
                predicate: &TargetPredicate::PowerAtMostSourcePower,
            }),
            program: &[Instruction::return_targets(ReturnSpec::OWNER)],
        },
    ],
    ..CardRules::EMPTY
};
