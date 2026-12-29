pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::TRAMPLE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 2,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            program: &[
                Instruction::AnimateEarthbendTargets,
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 4),
                Instruction::RegisterEarthbendReturn,
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::PlayerDamaged {
                subject: DamageSubject::Source,
                combat_only: true,
                opponent_only: false,
                one_or_more: false,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::affect_group(
                    BattlefieldGroup::Matching(&[BattlefieldFilter {
                        kinds: 2,
                        ..BattlefieldFilter::YOURS
                    }]),
                    BattlefieldGroupEffect::UNTAP,
                ),
                Instruction::AdditionalLandCreatureCombat,
            ],
        },
    ],
    ..CardRules::EMPTY
};
