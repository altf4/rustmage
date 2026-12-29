pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfTurnedFaceUp,
        targets: one(TargetRule::opposing_permanent(
            ARTIFACT_KIND | ENCHANTMENT_KIND,
        )),
        program: &[Instruction::DESTROY],
    }],
    extras: &CardExtras {
        disguise: Some(DisguiseSpec::fixed(ManaCost {
            colored: [0, 0, 0, 0, 1, 0],
            generic: 5,
        })),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
