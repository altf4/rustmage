// Direct typed behavior from the pinned Oracle and XMage sources.
const CONTROLLED_CREATURES: &[BattlefieldFilter] = &[BattlefieldFilter::YOUR_CREATURE];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 10),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfTurnedFaceUp,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::affect_group(
                CONTROLLED_CREATURES,
                BattlefieldGroupEffect::Grant(Keywords::HEXPROOF),
            ),
            Instruction::affect_group(CONTROLLED_CREATURES, BattlefieldGroupEffect::UNTAP),
        ],
    }],
    extras: &CardExtras {
        disguise: Some(DisguiseSpec::fixed(ManaCost {
            colored: [1, 0, 0, 0, 0, 0],
            generic: 2,
        })),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
