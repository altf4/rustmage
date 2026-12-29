pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::EnchantmentEntersYou,
        targets: one(TargetRule::OTHER_CREATURE),
        program: &[
            Instruction::MayIfSourceOnBattlefield { skip: 1 },
            Instruction::CopyTargetRetainingThisTrigger,
        ],
    }],
    ..CardRules::EMPTY
};
