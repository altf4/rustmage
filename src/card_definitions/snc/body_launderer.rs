// Typed implementation from the pinned Oracle and XMage sources.
const GRAVE_CREATURE: TargetRule = TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 1,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::CreatureDies {
                relation: CastRelation::You,
                other: true,
                nontoken: true,
                subtype: None,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::Connive {
                subject: Subject::Source,
                amount: 1,
            }],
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
            program: &[Instruction::ReturnTargets(ReturnSpec::OWNER)],
        },
    ],
    ..CardRules::EMPTY
};
