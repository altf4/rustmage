// Direct typed behavior from complete pinned Oracle/XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        targets: TargetPlan::up_to(
            1,
            TargetRule::graveyard(CREATURE_KIND, TargetRelation::DamagedPlayer),
        ),
        program: &[Instruction::ReturnToBattlefieldAttacking(
            PlayerSet::DamagedPlayer,
        )],
    }],
    keywords: Keywords::FIRST_STRIKE,
    extras: &CardExtras {
        sneak_costs: &[ManaCost {
            colored: [0, 0, 2, 0, 0, 0],
            generic: 3,
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
