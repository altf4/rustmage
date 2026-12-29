pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[Instruction::grow_group(
                BattlefieldGroup::Creatures(&[CreatureFilter {
                    other: true,
                    attacking: true,
                    ..CreatureFilter::ANY
                }]),
                1,
                0,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: 1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            program: &[Instruction::Tap],
        },
    ],
    ..CardRules::EMPTY
};
