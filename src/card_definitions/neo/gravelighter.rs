pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::CreaturesDiedThisTurn),
                minimum: 1,
                skip: 2,
            },
            Instruction::draw(1),
            Instruction::Skip(1),
            Instruction::sacrifice(PlayerSet::Each, SacrificeFilter::CREATURE, 1),
        ],
    }],
    ..CardRules::EMPTY
};
