// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::ControlledCreatureAttacksAlone,
            targets: TargetPlan::NONE,
            program: &[Instruction::GrantKeywords {
                subject: Subject::Entering,
                keywords: Keywords::DOUBLE_STRIKE,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            targets: one(TargetRule::Object(ObjectTarget {
                kinds: PERMANENT_KINDS,
                max_mana: 3,
                ..ObjectTarget::YOUR_GRAVEYARD
            })),
            program: &[Instruction::return_targets(ReturnSpec::OWNER)],
        },
    ],
    ..CardRules::EMPTY
};
