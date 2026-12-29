// Complete typed Oracle obligations; the exact returned creature owns both acquired abilities.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::TRAMPLE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::Object(ObjectTarget {
                kinds: CREATURE_KIND,
                max_mana: 3,
                ..ObjectTarget::YOUR_GRAVEYARD
            })),
            program: &[Instruction::ReturnToBattlefieldWithAttackTrigger(1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Granted(&TriggerCondition::COMBAT_DAMAGE_TO_PLAYER),
            targets: TargetPlan::NONE,
            program: &[Instruction::SacrificeSource],
        },
    ],
    extras: &CardExtras {
        mayhem_cost: Some(ManaCost {
            colored: [0, 0, 1, 1, 0, 0],
            generic: 0,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
