pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::TRAMPLE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::your_permanent(2)),
            program: &[
                Instruction::AnimateEarthbendTargets,
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 4),
                Instruction::RegisterEarthbendReturn,
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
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
