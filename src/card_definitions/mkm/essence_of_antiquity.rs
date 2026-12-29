// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 10),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfTurnedFaceUp,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::grant_group(BattlefieldGroup::YOUR_CREATURES, Keywords::HEXPROOF),
            Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::UNTAP,
            ),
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
