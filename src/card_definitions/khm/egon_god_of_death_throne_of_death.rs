pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExileGraveyardCardsThenSkip { amount: 2, skip: 2 },
            Instruction::SacrificeSource,
            Instruction::draw(1),
        ],
    }],
    ..CardRules::EMPTY
};
