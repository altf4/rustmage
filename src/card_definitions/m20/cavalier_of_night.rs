pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::LIFELINK,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MaySacrifice {
                    filter: SacrificeFilter::OTHER_CREATURE,
                    relative_to_grantor: false,
                    skip_if_unpaid: 1,
                },
                Instruction::Reflexive { ability: 1 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[Instruction::Destroy],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: one(TargetRule::Object(ObjectTarget {
                kinds: 1,
                max_mana: 3,
                ..ObjectTarget::YOUR_GRAVEYARD
            })),
            program: &[Instruction::ReturnTargets(ReturnSpec::OWNER)],
        },
    ],
    ..CardRules::EMPTY
};
