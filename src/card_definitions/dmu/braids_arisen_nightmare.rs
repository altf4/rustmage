pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_END_STEP,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::may_sacrifice_remembering(
                SacrificeFilter {
                    kinds: 1 | 2 | 16 | 32 | 64,
                    ..SacrificeFilter::ANY
                },
                SacrificeValue::CardTypes,
                3,
            ),
            Instruction::OpponentMaySacrificeMatchingCardType { skip_if_paid: 2 },
            Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(2)),
            Instruction::draw(1),
        ],
    }],
    ..CardRules::EMPTY
};
