pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledCreatureTrigger {
            ability: 0,
            other: false,
            nontoken: false,
        }],
    }],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Granted(&TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Noncreature,
                ordinal: None,
            }),
            targets: TargetPlan::NONE,
            program: &[Instruction::grow(Subject::Source, 1, 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Filtered {
                    base: &TargetRule::Object(ObjectTarget {
                        nonland: true,
                        ..ObjectTarget::GRAVEYARD
                    }),
                    predicate: &TargetPredicate::WithoutKinds(CREATURE_KIND),
                },
                predicate: &TargetPredicate::ManaValueLessThanSourcePower,
            }),
            program: &[Instruction::ExileTargetCopyCastFree],
        },
    ],
    ..CardRules::EMPTY
};
