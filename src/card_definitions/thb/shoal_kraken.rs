pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_ENCHANTMENT_ENTERS,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayDraw { skip: 2 },
            Instruction::draw(1),
            Instruction::discard(1),
        ],
    }],
    ..CardRules::EMPTY
};
